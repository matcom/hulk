use crate::{
    Error, Result, location,
    parse::{Kind, Node},
};
use Expr::{Construct, Lambda, Match, Ref};
use hulk_core::{Arm, Constant, Expr, Program, Type};

#[derive(Clone, Copy, PartialEq)]
enum Ty {
    Number,
    Text,
    Boolean,
    Unit,
    Line,
}
use Ty::*;

impl Ty {
    fn core(self) -> Type {
        match self {
            Number => Type::named("Number"),
            Text => Type::named("String"),
            Boolean => Type::named("Boolean"),
            Unit => Type::named("Unit"),
            Line => Type::Data("Option".into(), vec![Text.core()]),
        }
    }
    fn io(self) -> Type {
        Type::Data("IO".into(), vec![self.core()])
    }
}

fn name(n: &str) -> Expr {
    Expr::name(n)
}
fn tag(n: &str) -> Expr {
    Expr::tag(n, vec![])
}
fn call(n: &str, args: Vec<Expr>) -> Expr {
    name(n).call(args)
}
fn concat(x: Expr, y: Expr) -> Expr {
    call("concat", vec![x, y])
}

struct Action {
    ty: Ty,
    expr: Expr,
}

impl Action {
    fn pure(ty: Ty, value: Expr) -> Self {
        Self {
            ty,
            expr: Ref("pure".into(), vec![ty.core()]).call(vec![value]),
        }
    }

    // Only the continuation can see the parameter. Each source subtree is
    // closed, so its own bindings may safely reuse the same local names.
    fn bind(self, param: &str, next: Self) -> Self {
        let ty = next.ty;
        let k = Lambda(
            vec![(param.into(), self.ty.core())],
            ty.io(),
            Box::new(next.expr),
        );
        Self {
            ty,
            expr: Ref("bind".into(), vec![self.ty.core(), ty.core()]).call(vec![self.expr, k]),
        }
    }

    fn write(channel: &str, message: Expr, next: Self) -> Self {
        let ty = next.ty;
        let k = Lambda(vec![], ty.io(), Box::new(next.expr));
        Self {
            ty,
            expr: Construct(
                "Write".into(),
                vec![ty.core()],
                vec![tag(channel), message, k],
            ),
        }
    }
}

// Balance long blocks to avoid a linear chain of nested continuations.
fn sequence(items: &mut impl Iterator<Item = Action>, count: usize) -> Action {
    match count {
        0 => Action::pure(Unit, tag("MkUnit")),
        1 => match items.next() {
            Some(x) => x,
            None => unreachable!("block length"),
        },
        _ => sequence(items, count / 2).bind("_", sequence(items, count - count / 2)),
    }
}

struct Translator<'a> {
    source: &'a str,
    constants: Vec<(String, Constant)>,
}

pub fn program(source: &str, root: Node<'_>) -> Result<Program> {
    let mut tr = Translator {
        source,
        constants: vec![],
    };
    let action = tr.lower(root)?;
    let p = Program::with_prelude(action.expr, tr.constants);
    let actual = p.check().map_err(|_| Error {
        phase: "core",
        offset: 0,
        code: "invalid_translation",
    })?;
    if actual != action.ty.io() {
        return Err(Error {
            phase: "core",
            offset: 0,
            code: "wrong_entry_type",
        });
    }
    Ok(p)
}

impl Translator<'_> {
    fn constant(&mut self, c: Constant) -> Expr {
        let id = format!("$literal{}", self.constants.len());
        self.constants.push((id.clone(), c));
        name(&id)
    }

    fn text(&mut self, s: &str) -> Expr {
        self.constant(Constant::Text(s.into()))
    }

    fn show(&mut self, ty: Ty, var: &str, debug: bool, at: usize) -> Result<Expr> {
        let x = name(var);
        Ok(match ty {
            Number => call("showNumber", vec![x]),
            Text if debug => call("quote", vec![x]),
            Text => x,
            Boolean => branches(x, self.text("true"), self.text("false")),
            Unit => self.text("()"),
            Line => return Err(Error::check(at, "not_printable")),
        })
    }
    fn lower(&mut self, node: Node<'_>) -> Result<Action> {
        let at = node.offset;
        let bad = Error::check(at, "operand_type");
        Ok(match node.kind {
            Kind::Number(n) => Action::pure(Number, self.constant(Constant::Number(n))),
            Kind::Text(s) => Action::pure(Text, self.constant(Constant::Text(s))),
            Kind::Boolean(b) => Action::pure(Boolean, tag(if b { "True" } else { "False" })),
            Kind::Block(nodes) => {
                let count = nodes.len();
                let items = nodes
                    .into_iter()
                    .map(|n| self.lower(n))
                    .collect::<Result<Vec<_>>>()?;
                sequence(&mut items.into_iter(), count)
            }
            Kind::Read => Action {
                ty: Line,
                expr: Construct(
                    "Read".into(),
                    vec![Line.core()],
                    vec![Ref("pure".into(), vec![Line.core()])],
                ),
            },
            Kind::Extract(label, x) => {
                let arg = self.lower(*x)?;
                if arg.ty != Line {
                    return Err(bad);
                }
                let (line, col) = location(self.source, at);
                let message = self.text(&format!("{line}:{col}: runtime empty_option: {label}"));
                let arms = vec![
                    Arm(
                        "None".into(),
                        vec![],
                        Construct("Fail".into(), vec![Text.core()], vec![message]),
                    ),
                    Arm(
                        "Some".into(),
                        vec!["s".into()],
                        Action::pure(Text, name("s")).expr,
                    ),
                ];
                arg.bind(
                    "opt",
                    Action {
                        ty: Text,
                        expr: Match(Box::new(name("opt")), arms),
                    },
                )
            }
            Kind::Print(x) => {
                let arg = self.lower(*x)?;
                let text = self.show(arg.ty, "x", false, at)?;
                arg.bind(
                    "x",
                    Action::write("Stdout", text, Action::pure(Unit, tag("MkUnit"))),
                )
            }
            Kind::Debug(label, x) => {
                let arg = self.lower(*x)?;
                let ty = arg.ty;
                let text = concat(
                    self.text(&format!("{label} = ")),
                    self.show(ty, "x", true, at)?,
                );
                arg.bind(
                    "x",
                    Action::write("Stderr", text, Action::pure(ty, name("x"))),
                )
            }
            Kind::Neg(x) => {
                let arg = self.lower(*x)?;
                if arg.ty != Number {
                    return Err(bad);
                }
                arg.bind("x", Action::pure(Number, call("neg", vec![name("x")])))
            }
            Kind::Binary(op, x, y) => {
                let left = self.lower(*x)?;
                let right = self.lower(*y)?;
                let result = match op {
                    "@" | "@@" => {
                        let mut a = self.show(left.ty, "a", false, at)?;
                        if op == "@@" {
                            a = concat(a, self.text(" "));
                        }
                        Action::pure(Text, concat(a, self.show(right.ty, "b", false, at)?))
                    }
                    _ if left.ty != right.ty => return Err(bad),
                    "==" | "!=" | "<" | ">" | "<=" | ">=" => {
                        Action::pure(Boolean, compare(op, left.ty).ok_or(bad)?)
                    }
                    _ if left.ty == Number => {
                        let f = match op {
                            "+" => "add",
                            "-" => "sub",
                            "*" => "mul",
                            "/" => "div",
                            "%" => "rem",
                            "^" => "pow",
                            _ => unreachable!("arithmetic operator"),
                        };
                        Action::pure(Number, call(f, vec![name("a"), name("b")]))
                    }
                    _ => return Err(bad),
                };
                left.bind("a", right.bind("b", result))
            }
        })
    }
}

fn branches(x: Expr, yes: Expr, no: Expr) -> Expr {
    Match(
        Box::new(x),
        vec![
            Arm("True".into(), vec![], yes),
            Arm("False".into(), vec![], no),
        ],
    )
}

fn not(x: Expr) -> Expr {
    branches(x, tag("False"), tag("True"))
}

fn compare(op: &str, ty: Ty) -> Option<Expr> {
    let eq = matches!(op, "==" | "!=");
    // Reverse already-bound values for greater-than. Reads stay in source order.
    let pair = if matches!(op, ">" | ">=") {
        vec![name("b"), name("a")]
    } else {
        vec![name("a"), name("b")]
    };
    let result = match ty {
        Number => call(
            if eq {
                "eqNumber"
            } else if op.len() == 1 {
                "ltNumber"
            } else {
                "leNumber"
            },
            pair,
        ),
        Text => call(
            if eq {
                "eqString"
            } else if op.len() == 1 {
                "ltString"
            } else {
                "leString"
            },
            pair,
        ),
        Boolean if eq => branches(name("a"), name("b"), not(name("b"))),
        Unit if eq => tag("True"),
        Line if eq => line_equality(),
        _ => return None,
    };
    Some(if op == "!=" { not(result) } else { result })
}

fn line_equality() -> Expr {
    let cases = |n: &str, none, some| {
        Match(
            Box::new(name(n)),
            vec![
                Arm("None".into(), vec![], none),
                Arm("Some".into(), vec![format!("{n}Line")], some),
            ],
        )
    };
    cases(
        "a",
        cases("b", tag("True"), tag("False")),
        cases(
            "b",
            tag("False"),
            call("eqString", vec![name("aLine"), name("bLine")]),
        ),
    )
}
