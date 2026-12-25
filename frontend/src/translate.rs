use crate::{
    Error, Result,
    check::{Comparison, Operation as Op, Ty, Typed},
    ir::{Branch as Arm, Fragment as Expr, Function, Lowered},
    location,
    parse::Tree,
};
use Ty::*;
use hulk_core::{Constant, Data, Type, Value};
use std::collections::BTreeMap;
impl Ty {
    fn core(self) -> Type {
        match self {
            Number => Type::named("Number"),
            Range => Type::named("Range"),
            Text => Type::named("String"),
            Boolean => Type::named("Boolean"),
            Unit => Type::named("Unit"),
            Line => Type::Data("Option".into(), vec![Text.core()]),
            Union(_) => Type::named(&String::from(self)),
        }
    }
    fn constructor(self, member: Ty) -> String {
        format!("$inject[{}][{}]", String::from(self), String::from(member))
    }

    pub fn declaration(self) -> Data {
        Data {
            name: self.into(),
            params: vec![],
            constructors: self
                .members()
                .map(|t| (self.constructor(t), vec![t.core()]))
                .collect(),
        }
    }

    // Only the observation strips the generated injection. Captures and
    // pending actions keep the exact checked Core representation.
    pub fn concrete<'a, 'v>(self, value: &'v Value<'a>) -> Option<(Ty, &'v Value<'a>)> {
        if !matches!(self, Union(_)) {
            return Some((self, value));
        }
        let Value::Tag(tag, fields) = value else {
            return None;
        };
        let [field] = fields.as_ref() else {
            return None;
        };
        let member = self.members().find(|&t| self.constructor(t) == *tag)?;
        Some((member, field))
    }

    pub fn io(self) -> Type {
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

type Updates = BTreeMap<usize, Ty>;

fn local(id: &usize) -> String {
    format!("$local{id}")
}

// The first field is the result. The remaining fields follow declaration ID order.
pub fn state_data(arity: usize) -> Data {
    let count = arity - 1;
    let params: Vec<_> = (0..arity).map(|i| format!("T{i}")).collect();
    let fields = params.iter().cloned().map(Type::Var).collect();
    Data {
        name: format!("$State{count}"),
        params,
        constructors: vec![(format!("$Pack{count}"), fields)],
    }
}

struct Action {
    updates: Updates,
    ty: Ty,
    expr: Expr,
}

impl Action {
    fn pure(ty: Ty, value: Expr) -> Self {
        Self {
            updates: Updates::new(),
            ty,
            expr: Expr::reference("pure".into(), vec![ty.core()]).call(vec![value]),
        }
    }

    fn result_type(&self) -> Type {
        if self.updates.is_empty() {
            self.ty.core()
        } else {
            Type::Data(
                format!("$State{}", self.updates.len()),
                Self::fields(self.ty, &self.updates),
            )
        }
    }

    fn fields(ty: Ty, updates: &Updates) -> Vec<Type> {
        std::iter::once(ty.core())
            .chain(updates.values().map(|t| t.core()))
            .collect()
    }

    fn pack(ty: Ty, updates: Updates, value: &str, assigned: Option<usize>) -> Self {
        if updates.is_empty() {
            return Self::pure(ty, name(value));
        }
        let fields = std::iter::once(name(value))
            .chain(updates.keys().map(|id| {
                if Some(*id) == assigned {
                    name(value)
                } else {
                    name(&local(id))
                }
            }))
            .collect();
        let data = Expr::construct(
            format!("$Pack{}", updates.len()),
            Self::fields(ty, &updates),
            fields,
        );
        let mut action = Self {
            ty,
            updates,
            expr: data,
        };
        action.expr =
            Expr::reference("pure".into(), vec![action.result_type()]).call(vec![action.expr]);
        action
    }

    // Unpack only after success. The match shadows old locals throughout
    // the continuation, including closures suspended at the next read.
    fn then(self, param: &str, mut next: Self) -> Self {
        let input = self.result_type();
        let output = next.result_type();
        let parameter = if self.updates.is_empty() {
            param
        } else {
            let names = std::iter::once(param.to_owned())
                .chain(self.updates.keys().map(local))
                .collect();
            next.expr = Expr::cases(
                name("$state"),
                vec![Arm(
                    format!("$Pack{}", self.updates.len()),
                    names,
                    next.expr,
                )],
            );
            "$state"
        };
        let k = Expr::lambda(
            vec![(parameter.into(), input.clone())],
            Type::Data("IO".into(), vec![output.clone()]),
            next.expr,
        );
        next.expr = Expr::reference("bind".into(), vec![input, output]).call(vec![self.expr, k]);
        next
    }

    // Forward untouched locals at a join, or drop locals leaving scope.
    fn project(self, updates: Updates) -> Self {
        if self.updates == updates {
            return self;
        }
        let result = Self::pack(self.ty, updates, "$result", None);
        self.then("$result", result)
    }

    fn bind(self, param: &str, next: Self) -> Self {
        let mut updates = next.updates.clone();
        updates.extend(&self.updates);
        self.then(param, next.project(updates))
    }

    // A smaller union must be unpacked before injection into the larger one.
    // Bind once outside the match so effects cannot be duplicated.
    fn widen(self, target: Ty) -> Self {
        if self.ty == target {
            return self;
        }
        let inject =
            |member, var| Expr::construct(target.constructor(member), vec![], vec![name(var)]);
        let value = match self.ty {
            Union(_) => Expr::cases(
                name("value"),
                self.ty
                    .members()
                    .map(|member| {
                        Arm(
                            self.ty.constructor(member),
                            vec!["field".into()],
                            inject(member, "field"),
                        )
                    })
                    .collect(),
            ),
            member => inject(member, "value"),
        };
        self.bind("value", Self::pure(target, value))
    }

    // Keep both IO actions inside the match. Only the chosen arm runs.
    fn select(self, yes: Self, no: Self) -> Self {
        let mut updates = yes.updates.clone();
        updates.extend(&no.updates);
        let yes = yes.project(updates.clone());
        let no = no.project(updates.clone());
        self.bind(
            "condition",
            Self {
                updates,
                ty: yes.ty,
                expr: branches(name("condition"), yes.expr, no.expr),
            },
        )
    }

    fn write(channel: &str, message: Expr, mut next: Self) -> Self {
        let output = next.result_type();
        let k = Expr::lambda(
            vec![],
            Type::Data("IO".into(), vec![output.clone()]),
            next.expr,
        );
        next.expr = Expr::construct("Write".into(), vec![output], vec![tag(channel), message, k]);
        next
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
    bindings: Vec<(usize, Ty)>,
    functions: Vec<Function>,
    failure_sites: BTreeMap<String, crate::Span>,
    constants: Vec<(String, Constant)>,
}

pub fn lower(source: &str, tree: Tree<Typed>) -> Result<Lowered> {
    let mut tr = Translator {
        source,
        bindings: vec![],
        functions: vec![],
        constants: vec![],
        failure_sites: Default::default(),
    };
    let mut data = BTreeMap::new();
    let mut actions: Vec<Action> = vec![];
    let spans: Vec<_> = tree.nodes.iter().map(|n| n.span).collect();
    for node in tree.nodes {
        let at = node.site[0];
        let bad = Error::core(at, "invalid_translation");
        let start = actions.len().checked_sub(node.children.len()).ok_or(bad)?;
        let args = actions.split_off(start);
        let ty = node.kind.ty;
        if let Union(bits) = ty {
            data.entry(bits).or_insert_with(|| ty.declaration());
        }
        let span = node.span;
        let mut action = tr.lower(node, args, &spans)?;
        if ty != action.ty {
            return Err(bad);
        }
        action.expr.locate(span);
        actions.push(action);
    }
    if actions.len() != 1 {
        return Err(Error::core(0, "invalid_translation"));
    }
    let action = actions.remove(0);
    // Balanced blocks can introduce intermediate products of different
    // arities. Collect exactly the declarations the finished term uses.
    let mut states = BTreeMap::new();
    for term in tr
        .functions
        .iter()
        .flat_map(|f| &f.terms)
        .chain(&action.expr.0)
    {
        if let crate::ir::Form::Construct(n, _, arity) = &term.form
            && n.starts_with("$Pack")
        {
            states.entry(*arity).or_insert_with(|| state_data(*arity));
        }
    }
    Ok(Lowered {
        functions: tr.functions,
        source_type: action.ty,
        data: data.into_values().chain(states.into_values()).collect(),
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
            Range => call("showRange", vec![x]),
            Text if debug => call("quote", vec![x]),
            Text => x,
            Boolean => branches(x, self.text("true"), self.text("false")),
            Unit => self.text("()"),
            Line => return Err(Error::check(at, "not_printable")),
            Union(_) => {
                let mut arms = vec![];
                for member in ty.members() {
                    arms.push(Arm(
                        ty.constructor(member),
                        vec!["field".into()],
                        self.show(member, "field", debug, at)?,
                    ));
                }
                Expr::cases(x, arms)
            }
        })
    }

    // Specialize Appendix D's walk to this body and its live locals.
    // The range and private index never enter the source environment.
    fn walk(
        &mut self,
        ty: Ty,
        id: usize,
        source: Action,
        body: Action,
        span: crate::Span,
    ) -> Action {
        let function = format!("$walk{}", self.functions.len());
        let inputs = [
            ("$range".into(), Range.core()),
            ("$index".into(), Type::named("Index")),
            ("$last".into(), ty.core()),
        ]
        .into_iter()
        .chain(self.bindings.iter().map(|(i, t)| (local(i), t.core())))
        .collect();
        let updates = body.updates.clone();
        let invoke = |index| Action {
            ty,
            updates: updates.clone(),
            expr: call(
                &function,
                [name("$range"), index, name("$last")]
                    .into_iter()
                    .chain(self.bindings.iter().map(|(i, _)| name(&local(i))))
                    .collect(),
            ),
        };
        let again = body
            .widen(ty)
            .then("$last", invoke(call("advance", vec![name("$index")])));
        let exit = Action::pack(ty, updates.clone(), "$last", None);
        let mut step = Expr::cases(
            call("at", vec![name("$range"), name("$index")]),
            vec![
                Arm("End".into(), vec![], exit.expr),
                Arm("Yield".into(), vec![local(&id)], again.expr),
            ],
        );
        step.locate(span);
        let start = Action::pure(Unit, tag("MkUnit"))
            .widen(ty)
            .then("$last", invoke(call("first", vec![])));
        self.functions.push(Function {
            name: function,
            inputs,
            result: Type::Data("IO".into(), vec![start.result_type()]),
            terms: step.0,
        });
        source.bind("$range", start)
    }

    fn range(&mut self, mut args: Vec<Action>, sites: [crate::Span; 3]) -> Action {
        use hulk_number::RangeError::*;
        if args.len() == 2 {
            args.push(Action::pure(
                Number,
                self.constant(Constant::Number(1.into())),
            ));
        }
        let mut arms = vec![Arm(
            "Valid".into(),
            vec!["r".into()],
            Action::pure(Range, name("r")).expr,
        )];
        for (tag, error, span) in [
            ("BadStart", BadStart, sites[0]),
            ("BadEnd", BadEnd, sites[1]),
            ("BadStep", BadStep, sites[2]),
            ("ZeroStep", ZeroStep, sites[2]),
        ] {
            let (line, col) = location(self.source, span[0]);
            let code = if error == ZeroStep {
                "zero_step"
            } else {
                "nonfinite_range"
            };
            let message = format!("{line}:{col}: runtime {code}: {error}");
            let constant = self.text(&message);
            self.failure_sites.insert(message, span);
            let mut fail = Expr::construct("Fail".into(), vec![Range.core()], vec![constant]);
            fail.locate(span);
            arms.push(Arm(tag.into(), vec![], fail));
        }
        let params = ["a", "b", "s"];
        let validation = call("validate", params.map(name).into());
        let mut action = Action {
            ty: Range,
            updates: Updates::new(),
            expr: Expr::cases(validation, arms),
        };
        for (arg, param) in args.into_iter().zip(params).rev() {
            action = arg.bind(param, action);
        }
        action
    }

    fn while_loop(&mut self, ty: Ty, condition: Action, body: Action, span: crate::Span) -> Action {
        let function = format!("$while{}", self.functions.len());
        let mut updates = condition.updates.clone();
        updates.extend(&body.updates);
        let inputs = std::iter::once(("$last".into(), ty.core()))
            .chain(self.bindings.iter().map(|(id, t)| (local(id), t.core())))
            .collect();
        let invoke = || Action {
            ty,
            updates: updates.clone(),
            expr: call(
                &function,
                std::iter::once(name("$last"))
                    .chain(self.bindings.iter().map(|(id, _)| name(&local(id))))
                    .collect(),
            ),
        };

        // Both exits already provide all updated locals. Use then, not bind:
        // projecting state after the recursive call would retain one
        // continuation per iteration. The last test also updates the exit.
        let again = body.widen(ty).then("$last", invoke());
        let mut exit = Action::pack(ty, updates.clone(), "$last", None);
        exit.expr = branches(name("$test"), again.expr, exit.expr);
        let mut step = condition.then("$test", exit);
        step.expr.locate(span);
        let start = Action::pure(Unit, tag("MkUnit"))
            .widen(ty)
            .then("$last", invoke());
        self.functions.push(Function {
            name: function,
            inputs,
            result: Type::Data("IO".into(), vec![step.result_type()]),
            terms: step.expr.0,
        });
        start
    }

    fn lower(
        &mut self,
        node: crate::parse::Node<Typed>,
        args: Vec<Action>,
        spans: &[crate::Span],
    ) -> Result<Action> {
        let typed = node.kind;
        let site = node.site;
        let span = node.span;
        let at = site[0];
        let bad = Error::core(at, "invalid_translation");
        let count = args.len();
        let mut args = args.into_iter();
        let result = match typed.operation {
            Op::Local(id) => Action::pure(typed.ty, name(&local(&id))),
            Op::Assign(id) => {
                // The checked left child identifies a location. Never read its old value.
                args.next().ok_or(bad)?;
                let rhs = args.next().ok_or(bad)?.widen(typed.ty);
                let mut updates = rhs.updates.clone();
                updates.insert(id, typed.ty);
                rhs.then(
                    "$assigned",
                    Action::pack(typed.ty, updates, "$assigned", Some(id)),
                )
            }
            Op::Bind { declaration, .. } => {
                self.bindings.push((declaration.id, typed.ty));
                args.next().ok_or(bad)?
            }
            Op::Let => {
                // Wrap the body from right to left so the first initializer runs first.
                let mut body = args.next_back().ok_or(bad)?;
                for init in args.by_ref().rev() {
                    let (id, _) = self.bindings.pop().ok_or(bad)?;
                    let mut outer = body.updates.clone();
                    outer.remove(&id);
                    body = init.bind(&local(&id), body.project(outer));
                }
                body
            }
            Op::Number(n) => Action::pure(Number, self.constant(Constant::Number(n))),
            Op::Text(s) => Action::pure(Text, self.constant(Constant::Text(s))),
            Op::Boolean(b) => Action::pure(Boolean, tag(if b { "True" } else { "False" })),
            Op::Block => sequence(&mut args, count),
            Op::ReadLine => Action {
                updates: Updates::new(),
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
                        updates: Updates::new(),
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
            Op::Range => {
                // A one-item block can lower to its child. Use the complete syntax
                // spans even if lowering drops a pair of braces.
                let mut sites = [site; 3];
                for (slot, child) in sites.iter_mut().zip(node.children) {
                    *slot = spans[child];
                }
                self.range(args.by_ref().collect(), sites)
            }
            Op::Iter(decl) => {
                self.bindings.push((decl.id, Number));
                args.next().ok_or(bad)?
            }
            Op::For => {
                let (id, _) = self.bindings.pop().ok_or(bad)?;
                self.walk(
                    typed.ty,
                    id,
                    args.next().ok_or(bad)?,
                    args.next().ok_or(bad)?,
                    span,
                )
            }
            Op::While => self.while_loop(
                typed.ty,
                args.next().ok_or(bad)?,
                args.next().ok_or(bad)?,
                span,
            ),
            Op::Conditional => {
                let condition = args.next().ok_or(bad)?;
                condition.select(
                    args.next().ok_or(bad)?.widen(typed.ty),
                    args.next().ok_or(bad)?.widen(typed.ty),
                )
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
