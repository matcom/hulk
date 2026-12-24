use crate::{
    Error, Result,
    check::{Comparison, Operation as Op, Ty, Typed},
    ir::{Branch as Arm, Fragment as Expr, Lowered},
    location,
    parse::Tree,
};
use Ty::*;
use hulk_core::{Constant, Type};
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
    Expr::reference(n.into(), vec![])
}
fn tag(n: &str) -> Expr {
    Expr::construct(n.into(), vec![], vec![])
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
            expr: Expr::reference("pure".into(), vec![ty.core()]).call(vec![value]),
        }
    }

    // The continuation alone sees the parameter. Source locals use $local IDs
    // so generated temporaries cannot capture a reference.
    fn bind(self, param: &str, next: Self) -> Self {
        let ty = next.ty;
        let k = Expr::lambda(vec![(param.into(), self.ty.core())], ty.io(), next.expr);
        Self {
            ty,
            expr: Expr::reference("bind".into(), vec![self.ty.core(), ty.core()])
                .call(vec![self.expr, k]),
        }
    }

    // Keep both IO actions inside the match. Only the chosen arm runs.
    fn select(self, yes: Self, no: Self) -> Self {
        self.bind(
            "condition",
            Self {
                ty: yes.ty,
                expr: branches(name("condition"), yes.expr, no.expr),
            },
        )
    }

    fn write(channel: &str, message: Expr, next: Self) -> Self {
        let ty = next.ty;
        let k = Expr::lambda(vec![], ty.io(), next.expr);
        Self {
            ty,
            expr: Expr::construct(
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
    bindings: Vec<usize>,
    failure_sites: std::collections::BTreeMap<String, crate::Span>,
    constants: Vec<(String, Constant)>,
}

pub fn lower(source: &str, tree: Tree<Typed>) -> Result<Lowered> {
    let mut tr = Translator {
        source,
        bindings: vec![],
        constants: vec![],
        failure_sites: Default::default(),
    };
    let mut actions: Vec<Action> = vec![];
    for node in tree.nodes {
        let at = node.site[0];
        let bad = Error::core(at, "invalid_translation");
        let start = actions.len().checked_sub(node.children.len()).ok_or(bad)?;
        let args = actions.split_off(start);
        let ty = node.kind.ty;
        let mut action = tr.lower(node.kind, args, node.site)?;
        if ty != action.ty {
            return Err(bad);
        }
        action.expr.locate(node.span);
        actions.push(action);
    }
    if actions.len() != 1 {
        return Err(Error::core(0, "invalid_translation"));
    }
    let action = actions.remove(0);
    Ok(Lowered {
        entry: action.ty.io(),
        terms: action.expr.0,
        failure_sites: tr.failure_sites,
        constants: tr.constants,
    })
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

    fn lower(&mut self, typed: Typed, args: Vec<Action>, site: crate::Span) -> Result<Action> {
        let at = site[0];
        let bad = Error::core(at, "invalid_translation");
        let count = args.len();
        let mut args = args.into_iter();
        let result = match typed.operation {
            Op::Local(id) => Action::pure(typed.ty, name(&format!("$local{id}"))),
            Op::Bind { declaration, .. } => {
                self.bindings.push(declaration.id);
                args.next().ok_or(bad)?
            }
            Op::Let => {
                // Wrap the body from right to left so the first initializer runs first.
                let mut body = args.next_back().ok_or(bad)?;
                for init in args.by_ref().rev() {
                    let id = self.bindings.pop().ok_or(bad)?;
                    body = init.bind(&format!("$local{id}"), body);
                }
                body
            }
            Op::Number(n) => Action::pure(Number, self.constant(Constant::Number(n))),
            Op::Text(s) => Action::pure(Text, self.constant(Constant::Text(s))),
            Op::Boolean(b) => Action::pure(Boolean, tag(if b { "True" } else { "False" })),
            Op::Block => sequence(&mut args, count),
            Op::ReadLine => Action {
                ty: Line,
                expr: Expr::construct(
                    "Read".into(),
                    vec![Line.core()],
                    vec![Expr::reference("pure".into(), vec![Line.core()])],
                ),
            },
            Op::Extract(label) => {
                let arg = args.next().ok_or(bad)?;

                let (line, col) = location(self.source, at);
                let description = format!("{line}:{col}: runtime empty_option: {label}");
                let message = self.text(&description);
                self.failure_sites.insert(description, site);
                let arms = vec![
                    Arm(
                        "None".into(),
                        vec![],
                        Expr::construct("Fail".into(), vec![Text.core()], vec![message]),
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
                        expr: Expr::cases(name("opt"), arms),
                    },
                )
            }
            Op::Print => {
                let arg = args.next().ok_or(bad)?;
                let text = self.show(arg.ty, "x", false, at)?;
                arg.bind(
                    "x",
                    Action::write("Stdout", text, Action::pure(Unit, tag("MkUnit"))),
                )
            }
            Op::Debug(label) => {
                let arg = args.next().ok_or(bad)?;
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
            Op::Conditional => {
                let condition = args.next().ok_or(bad)?;
                condition.select(args.next().ok_or(bad)?, args.next().ok_or(bad)?)
            }
            Op::And => args
                .next()
                .ok_or(bad)?
                .select(args.next().ok_or(bad)?, Action::pure(Boolean, tag("False"))),
            Op::Or => args
                .next()
                .ok_or(bad)?
                .select(Action::pure(Boolean, tag("True")), args.next().ok_or(bad)?),
            Op::Not => args
                .next()
                .ok_or(bad)?
                .bind("x", Action::pure(Boolean, not(name("x")))),
            Op::Neg => {
                let arg = args.next().ok_or(bad)?;

                arg.bind("x", Action::pure(Number, call("neg", vec![name("x")])))
            }

            op @ (Op::Arithmetic(_) | Op::Concat { .. } | Op::Compare { .. }) => {
                let left = args.next().ok_or(bad)?;
                let right = args.next().ok_or(bad)?;
                let result = match op {
                    Op::Arithmetic(f) => {
                        Action::pure(Number, call(f.name(), vec![name("a"), name("b")]))
                    }
                    Op::Concat { space } => {
                        let mut a = self.show(left.ty, "a", false, at)?;
                        if space {
                            a = concat(a, self.text(" "));
                        }
                        Action::pure(Text, concat(a, self.show(right.ty, "b", false, at)?))
                    }
                    Op::Compare { operator, operand } => {
                        Action::pure(Boolean, compare(operator, operand).ok_or(bad)?)
                    }
                    _ => return Err(bad),
                };
                left.bind("a", right.bind("b", result))
            }
        };
        if args.next().is_some() {
            return Err(bad);
        }
        Ok(result)
    }
}
fn branches(x: Expr, yes: Expr, no: Expr) -> Expr {
    Expr::cases(
        x,
        vec![
            Arm("True".into(), vec![], yes),
            Arm("False".into(), vec![], no),
        ],
    )
}

fn not(x: Expr) -> Expr {
    branches(x, tag("False"), tag("True"))
}

fn compare(op: Comparison, ty: Ty) -> Option<Expr> {
    use Comparison::*;
    let eq = matches!(op, Eq | Ne);
    // Reverse already-bound values for greater-than. Reads stay in source order.
    let pair = if matches!(op, Gt | Ge) {
        vec![name("b"), name("a")]
    } else {
        vec![name("a"), name("b")]
    };
    let result = match ty {
        Number => call(
            if eq {
                "eqNumber"
            } else if matches!(op, Lt | Gt) {
                "ltNumber"
            } else {
                "leNumber"
            },
            pair,
        ),
        Text => call(
            if eq {
                "eqString"
            } else if matches!(op, Lt | Gt) {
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
    Some(if op == Ne { not(result) } else { result })
}

fn line_equality() -> Expr {
    let cases = |n: &str, none, some| {
        Expr::cases(
            name(n),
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
