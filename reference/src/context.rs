//! Whole-program inference. A slot chooses one concrete type. A join keeps
//! every supplied type, even when its branches are mutually exclusive.
use crate::{
    Diagnostic, Span, Type,
    check::annotation,
    lexer::Kind,
    parser::{Arm, Form, Module, Syntax},
    pattern::{Coverage, Tag},
    solve::{Domain, Failure, System, ValueId, Var, bits},
};
use Type::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub(crate) struct Signature {
    pub(crate) params: Vec<Option<Type>>,
    pub(crate) result: Option<Type>,
}

#[derive(Default)]
pub(crate) struct Signatures<'a> {
    pub(crate) names: HashMap<&'a str, usize>,
    pub(crate) entries: Vec<Signature>,
    pub(crate) exact: HashSet<usize>,
    pub(crate) conflict: Option<Diagnostic>,
}

fn id(t: &Type) -> Option<ValueId> {
    Type::CONCRETE
        .iter()
        .position(|k| k == t)
        .map(|i| i as ValueId)
}

const COUNT: usize = Type::CONCRETE.len();
const ALL: Domain = Domain::MAX >> (Domain::BITS as usize - COUNT);
fn mask(t: &Type) -> Domain {
    id(t).map_or(0, |i| 1 << i)
}

fn domain(types: &[Type]) -> Domain {
    types.iter().fold(0, |m, t| m | mask(t))
}

fn ty(t: ValueId) -> Type {
    Type::CONCRETE[t as usize].clone()
}

type Node = usize;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct View(Var, Option<Tag>);
impl View {
    fn eval(self, t: ValueId) -> Option<ValueId> {
        match self.1 {
            None => Some(t),
            Some(tag) => tag.payload(&ty(t)).and_then(|k| id(&k)),
        }
    }
}

enum Flow {
    Slot(Var),
    Join(Vec<Node>),
    Arithmetic(Var, Vec<Node>),
    Payload(Node, Tag),
}

enum Rule<'s, 'a> {
    Same(Node, Var, Span),
    AnnotatedArgument(Node, Var, Span, Span),
    Match(Node, &'s [Arm<'a>], crate::Span),
    Print(Node, Span),
    Assign(Node, Node),
}

struct Argument {
    node: Node,
    expected: Type,
    site: Span,
    span: Span,
    intrinsic: Option<Type>,
}

#[derive(Default)]
struct Model<'s, 'a> {
    sys: System,
    vars: Vec<Vec<Var>>,
    returns: Vec<Node>,
    locals: Vec<(&'a str, Node, bool)>,
    flows: Vec<Flow>,
    sources: Vec<BTreeSet<View>>,
    calls: Vec<(usize, Span)>,
    arguments: BTreeMap<Var, Vec<Node>>,
    annotated: Vec<Argument>,
    rules: Vec<Rule<'s, 'a>>,
    digits: Vec<(usize, Var)>,
    sig: Signatures<'a>,
}
impl<'s, 'a> Model<'s, 'a> {
    fn flow(&mut self, f: Flow) -> Node {
        let i = self.flows.len();
        self.flows.push(f);
        i
    }

    fn slot(&mut self, v: Var) -> Node {
        self.flow(Flow::Slot(v))
    }

    fn fixed(&mut self, t: Type) -> Node {
        let v = self.sys.var(mask(&t));
        self.slot(v)
    }

    fn require(&mut self, n: Node, t: Type, site: Span) {
        let v = self.sys.var(mask(&t));
        self.rules.push(Rule::Same(n, v, site))
    }

    fn visit(&mut self, n: &'s Syntax<'a>) -> Result<Node, Diagnostic> {
        let name = n.token.text;
        self.sys.charge(1).map_err(|_| limit(n.span))?;
        let base = self.locals.len();
        match &n.form {
            Form::Variable => {
                self.sys
                    .charge(self.locals.len())
                    .map_err(|_| limit(n.span))?;
                return self
                    .locals
                    .iter()
                    .rev()
                    .find(|p| p.0 == name)
                    .map(|p| p.1)
                    .ok_or_else(|| n.span.error("check", "unknown_variable", name));
            }
            Form::Binding {
                annotation: hint,
                mutable,
            } => {
                let x = self.visit(&n.children[0])?;
                if let Some(a) = hint {
                    self.require(x, annotation(a)?, n.token.span)
                }
                self.locals.push((name, x, *mutable));
                return Ok(x);
            }
            Form::For(t) => {
                let src = self.visit(&n.children[0])?;
                self.require(src, Range, n.token.span);
                let i = self.fixed(Int);
                self.locals.push((t.text, i, false));
                let b = self.visit(&n.children[1])?;
                self.locals.truncate(base);
                let u = self.fixed(Unit);
                return Ok(self.flow(Flow::Join(vec![b, u])));
            }
            Form::Match(arms) => {
                let src = self.visit(&n.children[0])?;
                self.rules.push(Rule::Match(src, arms, n.token.span));
                let mut bodies = vec![];
                for a in arms {
                    if let Some((key, _)) = a.pattern.bound(None) {
                        let payload = if let Some(tag) = Tag::named(a.pattern.token.text) {
                            self.flow(Flow::Payload(src, tag))
                        } else {
                            src
                        };
                        self.locals.push((key, payload, false))
                    }
                    if let Some(g) = &a.guard {
                        let g = self.visit(g)?;
                        self.require(g, Boolean, a.arrow)
                    }
                    bodies.push(self.visit(&a.body)?);
                    self.locals.truncate(base)
                }
                return Ok(self.flow(Flow::Join(bodies)));
            }
            _ => {}
        }
        let args = n
            .children
            .iter()
            .map(|c| self.visit(c))
            .collect::<Result<Vec<_>, _>>()?;
        self.locals.truncate(base);
        if let Some(&i) = self.sig.names.get(name) {
            self.calls.push((i, n.token.span));
            if self.vars[i].len() != args.len() {
                return Err(n.token.span.error(
                    "check",
                    "arity",
                    format!("{name} expects {} arguments", self.vars[i].len()),
                ));
            }
            for (j, &a) in args.iter().enumerate() {
                let v = self.vars[i][j];
                self.rules.push(if self.sig.entries[i].params[j].is_some() {
                    Rule::AnnotatedArgument(a, v, n.token.span, n.children[j].span)
                } else {
                    self.arguments.entry(v).or_default().push(a);
                    Rule::Same(a, v, n.token.span)
                });
            }
            return Ok(self.returns[i]);
        }
        let valid = match name {
            "range" => matches!(args.len(), 2 | 3),
            "div" => args.len() == 2,
            "Int" | "Number" | "print" | "debug" => args.len() == 1,
            "readLine" => args.is_empty(),
            _ => true,
        };
        if !valid {
            return Err(n.token.span.error(
                "check",
                "arity",
                format!("wrong number of arguments for {name}"),
            ));
        }
        let result = match name {
            "(" | "{" | "let" => args.last().copied().unwrap_or_else(|| self.fixed(Unit)),
            "print" | "debug" | "@" | "@@" => {
                for &a in &args {
                    self.rules.push(Rule::Print(a, n.token.span))
                }
                match name {
                    "debug" if !args.is_empty() => args[0],
                    "@" | "@@" => self.fixed(String),
                    _ => self.fixed(Unit),
                }
            }
            "if" => {
                let mut branches = vec![];
                for (i, &a) in args.iter().enumerate() {
                    if i % 2 == 0 && i + 1 < args.len() {
                        self.require(a, Boolean, n.token.span)
                    } else {
                        branches.push(a)
                    }
                }
                self.flow(Flow::Join(branches))
            }
            "while" => {
                self.require(args[0], Boolean, n.token.span);
                let u = self.fixed(Unit);
                self.flow(Flow::Join(vec![u, args[1]]))
            }
            ":=" => {
                let target = &n.children[0];
                if !matches!(target.form, Form::Variable) {
                    return Err(target.span.error(
                        "check",
                        "invalid_target",
                        "expected a variable",
                    ));
                }
                if !self
                    .locals
                    .iter()
                    .rev()
                    .find(|l| l.0 == target.token.text)
                    .is_some_and(|l| l.2)
                {
                    return Err(target.span.error(
                        "check",
                        "read_only",
                        "cannot assign to a read-only variable",
                    ));
                }
                self.rules.push(Rule::Assign(args[0], args[1]));
                args[0]
            }
            "!" if matches!(n.form, Form::Not) => {
                self.require(args[0], Boolean, n.token.span);
                self.fixed(Boolean)
            }
            "!" => {
                let input = self
                    .sys
                    .var(domain(&[Line, Division, Conversion, SteppedRange]));
                self.rules.push(Rule::Same(args[0], input, n.token.span));
                let output = self.sys.var(domain(&[String, Int, Range]));
                self.sys
                    .relation(&[input, output], |r| match ty(r[0]) {
                        Line => ty(r[1]) == String,
                        SteppedRange => ty(r[1]) == Range,
                        _ => ty(r[1]) == Int,
                    })
                    .map_err(|_| limit(n.span))?;
                self.slot(output)
            }
            "true" | "false" => self.fixed(Boolean),
            "readLine" => self.fixed(Line),
            "&" | "|" | "/" | "^" | "Int" | "Number" | "range" | "div" => {
                let (a, r) = match name {
                    "&" | "|" => (Boolean, Boolean),
                    "/" | "^" => (Number, Number),
                    "Int" => (Number, Conversion),
                    "Number" => (Int, Number),
                    "div" => (Int, Division),
                    _ => (Int, if args.len() == 3 { SteppedRange } else { Range }),
                };
                for &v in &args {
                    self.require(v, a.clone(), n.token.span)
                }
                self.fixed(r)
            }
            "+" | "-" | "*" | "%" | "==" | "!=" | "<" | "<=" | ">" | ">=" => {
                let d = match name {
                    "==" | "!=" => domain(&[Int, Number, String, Boolean, Unit, Line]),
                    "<" | "<=" | ">" | ">=" => domain(&[Int, Number, String]),
                    _ => domain(&[Int, Number]),
                };
                let op = self.sys.var(d);
                for &a in &args {
                    self.rules.push(Rule::Same(a, op, n.token.span))
                }
                match name {
                    "+" | "-" | "*" => self.flow(Flow::Arithmetic(op, args)),
                    "%" => {
                        let out = self.sys.var(domain(&[Number, Division]));
                        self.sys
                            .relation(&[op, out], |r| (ty(r[0]) == Int) == (ty(r[1]) == Division))
                            .map_err(|_| limit(n.span))?;
                        self.slot(out)
                    }
                    _ => self.fixed(Boolean),
                }
            }
            _ => match n.token.kind {
                Kind::Number(_) if name.bytes().all(|c| c.is_ascii_digit()) => {
                    let v = self.sys.var(domain(&[Int, Number]));
                    self.digits.push((n.token.span.start.offset, v));
                    self.slot(v)
                }
                Kind::Number(_) => self.fixed(Number),
                Kind::Text(_) => self.fixed(String),
                _ => return Err(n.token.span.error("check", "unknown_function", name)),
            },
        };
        Ok(result)
    }

    // Compute the least fixed point once. A cycle with no seed contributes
    // nothing. Payloads cannot themselves be constructors in this subset.
    fn propagate_sources(&mut self, span: Span) -> Result<Vec<bool>, Diagnostic> {
        self.sources.resize_with(self.flows.len(), BTreeSet::new);
        let mut users = vec![Vec::new(); self.flows.len()];
        let mut queue = std::collections::VecDeque::new();
        for (i, flow) in self.flows.iter().enumerate() {
            match flow {
                Flow::Slot(v) => {
                    let x = View(*v, None);
                    self.sources[i].insert(x);
                    queue.push_back((i, x));
                }
                Flow::Join(nodes) | Flow::Arithmetic(_, nodes) => {
                    for &n in nodes {
                        users[n].push((i, None));
                    }
                }
                Flow::Payload(n, t) => users[*n].push((i, Some(*t))),
            }
        }
        const MAX_FLOW_FACTS: usize = 250_000;
        let mut remaining = MAX_FLOW_FACTS;
        while let Some((i, view)) = queue.pop_front() {
            self.sys.charge(users[i].len()).map_err(|_| limit(span))?;
            for &(j, tag) in &users[i] {
                if tag.is_some() && view.1.is_some() {
                    continue;
                }
                // Arithmetic preserves its operands' type. Its overload
                // slot constrains them, but cannot seed a recursive cycle.
                let x = match self.flows[j] {
                    Flow::Arithmetic(v, _) => View(v, None),
                    _ => View(view.0, tag.or(view.1)),
                };
                if self.sources[j].insert(x) {
                    remaining = remaining.checked_sub(1).ok_or_else(|| limit(span))?;
                    queue.push_back((j, x));
                }
            }
        }

        // A parameter's choice stays a single slot. Only the grounding
        // graph follows arguments into unannotated parameters. Otherwise
        // returning an argument could invent a source for the very result
        // that was passed in, or turn the parameter into a branch union.
        for (i, flow) in self.flows.iter().enumerate() {
            if let Flow::Slot(v) = flow
                && let Some(args) = self.arguments.get(v)
            {
                for &arg in args {
                    users[arg].push((i, None));
                }
            }
        }
        // Parameters that only forward one another can still be constrained
        // by their bodies. Only paths from unannotated returns need evidence
        // independent of those returns. Each pass visits each edge at most once.
        let mut reach = |mut marked: Vec<bool>| -> Result<Vec<bool>, Diagnostic> {
            let mut work: Vec<_> = (0..marked.len()).filter(|&i| marked[i]).collect();
            while let Some(i) = work.pop() {
                self.sys
                    .charge(1 + users[i].len())
                    .map_err(|_| limit(span))?;
                for &(j, _) in &users[i] {
                    if !std::mem::replace(&mut marked[j], true) {
                        work.push(j);
                    }
                }
            }
            Ok(marked)
        };
        let mut depends = vec![false; users.len()];
        for &n in &self.returns {
            depends[n] = matches!(self.flows[n], Flow::Join(_));
        }
        let depends = reach(depends)?;
        reach(depends.into_iter().map(|b| !b).collect())
    }

    fn inputs(&mut self, n: Node, span: Span) -> Result<Vec<View>, Diagnostic> {
        self.sys
            .charge(self.sources[n].len() * COUNT)
            .map_err(|_| limit(span))?;
        Ok(self.sources[n].iter().copied().collect())
    }
    // A required constructor needs one supplier in the union, not one per branch.
    fn any(&mut self, src: &[View], allowed: Domain, span: Span) -> Result<(), Diagnostic> {
        self.sys
            .charge(src.len() * COUNT)
            .map_err(|_| limit(span))?;
        let mut flags = BTreeMap::<Var, Domain>::new();
        for &v in src {
            let m = bits(self.sys.domains[v.0])
                .filter(|&t| v.eval(t).is_some_and(|k| allowed & (1 << k) != 0))
                .fold(0, |m, t| m | 1 << t);
            if m != 0 {
                *flags.entry(v.0).or_default() |= m
            }
        }
        if flags.iter().any(|(&k, &m)| self.sys.domains[k] == m) {
            return Ok(());
        }
        let flags = flags.into_iter().collect::<Vec<_>>();
        match *flags.as_slice() {
            [(k, m)] => {
                self.sys.domains[k] &= m;
                return Ok(());
            }
            [(i, a), (j, b)] => {
                self.sys
                    .relation(&[i, j], |r| a & (1 << r[0]) != 0 || b & (1 << r[1]) != 0)
                    .map_err(|_| limit(span))?;
                return Ok(());
            }
            _ => {}
        }
        let mut prev = self.sys.var(1);
        for (v, m) in flags {
            let next = self.sys.var(3);
            self.sys
                .relation(&[prev, v, next], |r| {
                    (r[0] != 0 || m & (1 << r[1]) != 0) == (r[2] != 0)
                })
                .map_err(|_| limit(span))?;
            prev = next
        }
        self.sys.domains[prev] &= 2;
        Ok(())
    }

    // A view contributes its projected type, not the whole subject.
    // A branch with no matching constructor contributes nothing. An
    // optional projection must not introduce a type on its own.
    fn concrete(&self, src: &[View]) -> Option<Type> {
        let mut certain = 0;
        let mut possible = 0;
        let mut payloads = BTreeMap::<Tag, Domain>::new();
        for &view in src {
            let mut candidates =
                bits(self.sys.domains[view.0]).map(|v| view.eval(v).map_or(0, |t| 1 << t));
            let first = candidates.next()?;
            let mut supplied = first;
            let mut common = first;
            for candidate in candidates {
                common &= candidate;
                supplied |= candidate;
            }
            if let Some(tag) = view.1 {
                *payloads.entry(tag).or_default() |= supplied;
            }
            certain |= common;
            possible |= supplied;
        }
        // Each bound constructor needs at least one supplier. If all
        // possible suppliers agree, their payload type is determined
        // even when the choice of supplier is still open.
        for types in payloads.into_values() {
            match types.count_ones() {
                0 => return None,
                1 => certain |= types,
                _ => {}
            }
        }
        if possible != certain {
            return None;
        }
        bits(certain).map(ty).reduce(|a, b| a.join(&b))
    }

    // Only diagnose a call after propagation and joint solving. Keep the
    // argument and call sites even if another parameter prevents replay.
    fn check_arguments(&mut self) -> Result<(), Diagnostic> {
        for arg in std::mem::take(&mut self.annotated) {
            let actual = match arg.intrinsic {
                Some(t) => Some(t),
                None => {
                    let src = self.inputs(arg.node, arg.site)?;
                    self.concrete(&src)
                }
            };
            if let Some(actual) = actual
                && !arg.expected.accepts(&actual)
            {
                return Err(crate::check::mismatch(
                    arg.site,
                    arg.span,
                    actual,
                    arg.expected,
                    "incompatible argument",
                ));
            }
        }
        Ok(())
    }

    fn emit(&mut self, span: Span) -> Result<(), Diagnostic> {
        let mut rules = std::mem::take(&mut self.rules);
        // Establish intrinsic operand types and coverage before a use can
        // discard a constructor needed by the pattern itself. Call arguments
        // can depend on the resulting projections. All relations still enter
        // the same system and propagate in both directions.
        let projected: Vec<_> = self
            .sources
            .iter()
            .map(|src| src.iter().any(|v| v.1.is_some()))
            .collect();
        let phase = |r: &Rule| match *r {
            Rule::Match(..) => 1,
            Rule::Same(n, ..) | Rule::Print(n, _) if projected[n] => 2,
            Rule::Assign(a, b) if projected[a] || projected[b] => 2,
            Rule::AnnotatedArgument(..) => 3,
            _ => 0,
        };
        rules.sort_by_key(phase);
        let mut current = 0;
        for rule in rules {
            if phase(&rule) != current {
                current = phase(&rule);
                match self.sys.propagate() {
                    Ok(()) => {}
                    Err(Failure::Conflict) => return Ok(()),
                    Err(Failure::Limit) => return Err(limit(span)),
                }
            }
            match rule {
                Rule::AnnotatedArgument(n, v, site, _) | Rule::Same(n, v, site) => {
                    let src = self.inputs(n, site)?;
                    if let Rule::AnnotatedArgument(_, _, _, arg) = rule {
                        // This parameter has a singleton domain fixed by its
                        // declaration. Record the argument before a conflict
                        // can prune its last eligible payload supplier.
                        let expected = ty(self.sys.domains[v].trailing_zeros() as ValueId);
                        self.annotated.push(Argument {
                            node: n,
                            expected,
                            site,
                            span: arg,
                            intrinsic: self.concrete(&src),
                        });
                    }
                    for x in src {
                        if matches!(rule, Rule::Same(..))
                            && x.1.is_none()
                            && self.sys.domains[x.0] & self.sys.domains[v] == 0
                        {
                            self.sig.conflict.get_or_insert_with(|| {
                                site.error("check", "operand_type", "incompatible constraints")
                            });
                        }
                        self.sys
                            .relation(&[x.0, v], |r| x.eval(r[0]).is_none_or(|t| t == r[1]))
                            .map_err(|_| limit(span))?
                    }
                }
                Rule::Print(n, site) => {
                    for x in self.inputs(n, site)? {
                        if x.1.is_none() && self.sys.domains[x.0] == mask(&Line) {
                            self.sig.conflict.get_or_insert_with(|| {
                                site.error("check", "operand_type", "value cannot be printed")
                            });
                        }
                        self.sys
                            .relation(&[x.0], |r| x.eval(r[0]) != id(&Line))
                            .map_err(|_| limit(span))?
                    }
                }
                Rule::Assign(dest, value) => {
                    let src = self.inputs(dest, span)?;
                    for x in self.inputs(value, span)? {
                        if let [y] = src.as_slice() {
                            self.sys
                                .relation(&[x.0, y.0], |r| {
                                    x.eval(r[0]).is_none_or(|t| Some(t) == y.eval(r[1]))
                                })
                                .map_err(|_| limit(span))?
                        } else {
                            for t in 0..COUNT as ValueId {
                                let mut state = self.sys.var(3);
                                self.sys
                                    .relation(&[x.0, state], |r| {
                                        (x.eval(r[0]) != Some(t)) == (r[1] == 1)
                                    })
                                    .map_err(|_| limit(span))?;
                                for &y in &src {
                                    let next = self.sys.var(3);
                                    self.sys
                                        .relation(&[state, y.0, next], |r| {
                                            (r[0] != 0 || y.eval(r[1]) == Some(t)) == (r[2] != 0)
                                        })
                                        .map_err(|_| limit(span))?;
                                    state = next;
                                }
                                self.sys.domains[state] &= 2;
                            }
                        }
                    }
                }
                Rule::Match(n, arms, site) => {
                    let src = self.inputs(n, span)?;
                    if let Some(t) = self.concrete(&src) {
                        let mut coverage = Coverage::default();
                        for a in arms {
                            let pat = a.pattern.check(&t, 0)?;
                            if !coverage.add(&pat, a.guard.is_some()) {
                                return Err(a.pattern.span.error(
                                    "check",
                                    "unreachable_arm",
                                    "earlier patterns cover this arm",
                                ));
                            }
                        }
                        if !coverage.complete(&t) {
                            return Err(site.error(
                                "check",
                                "non_exhaustive_match",
                                "patterns do not cover the subject",
                            ));
                        }
                        continue;
                    }
                    let mut seen: Vec<_> =
                        (0..COUNT as ValueId).map(|_| Coverage::default()).collect();
                    for arm in arms {
                        self.sys
                            .charge(COUNT + src.len())
                            .map_err(|_| limit(site))?;
                        let mut useful = 0;
                        let mut compatible = false;
                        for t in 0..COUNT as ValueId {
                            if let Ok(p) = arm.pattern.check(&ty(t), 0) {
                                compatible = true;
                                if seen[t as usize].add(&p, arm.guard.is_some()) {
                                    useful |= 1 << t;
                                }
                            }
                        }
                        if !compatible {
                            arm.pattern.check(&Union(Type::CONCRETE.to_vec()), 0)?;
                        }
                        if useful == 0 {
                            return Err(arm.pattern.span.error(
                                "check",
                                "unreachable_arm",
                                "no uncovered value matches this arm",
                            ));
                        }
                        // A digit pattern selects Number whenever the union
                        // includes Number. If only Int is fresh, exclude Number.
                        if arm.pattern.candidates() == [Number, Int] && useful & mask(&Number) == 0
                        {
                            for &x in &src {
                                self.sys.restrict(x.0, |t| x.eval(t) != id(&Number));
                            }
                        }
                        self.any(&src, useful, site)?
                    }
                    for x in src {
                        let before = self.sys.domains[x.0];
                        self.sys.restrict(x.0, |t| {
                            x.eval(t).is_none_or(|k| seen[k as usize].complete(&ty(k)))
                        });
                        if before != 0 && self.sys.domains[x.0] == 0 && before.count_ones() == 1 {
                            return Err(site.error(
                                "check",
                                "non_exhaustive_match",
                                "patterns do not cover the subject",
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn limit(span: Span) -> Diagnostic {
    span.error(
        "check",
        "inference_limit",
        "inference budget exhausted, add a type annotation",
    )
}

pub(crate) fn infer<'a>(module: &Module<'a>) -> Result<Signatures<'a>, Diagnostic> {
    let mut signatures = Signatures::default();
    for (i, decl) in module.functions.iter().enumerate() {
        let name = decl.name;
        if matches!(name.text, "print" | "debug") || signatures.names.insert(name.text, i).is_some()
        {
            return Err(name.span.error(
                "check",
                "duplicate_function",
                format!("cannot redefine {}", name.text),
            ));
        }
        let mut seen = HashSet::new();
        let mut params = Vec::new();
        for p in &decl.params {
            if !seen.insert(p.name.text) {
                return Err(p.name.span.error(
                    "check",
                    "duplicate_parameter",
                    format!("duplicate parameter {}", p.name.text),
                ));
            }
            params.push(p.annotation.as_ref().map(annotation).transpose()?);
        }
        signatures.entries.push(Signature {
            params,
            result: decl.result.as_ref().map(annotation).transpose()?,
        });
    }
    let mut m = Model {
        sig: signatures,
        ..Default::default()
    };
    for s in &m.sig.entries {
        let params = s
            .params
            .iter()
            .map(|p| m.sys.var(p.as_ref().map_or(ALL, mask)))
            .collect();
        m.vars.push(params);
        let ret = m.flows.len();
        m.returns.push(ret);
        m.flows.push(match &s.result {
            Some(t) => Flow::Slot(m.sys.var(mask(t))),
            None => Flow::Join(vec![]),
        });
    }
    for (i, f) in module.functions.iter().enumerate() {
        m.locals.clear();
        for (j, p) in f.params.iter().enumerate() {
            let n = m.slot(m.vars[i][j]);
            m.locals.push((p.name.text, n, false))
        }
        let body = m.visit(&f.body)?;
        if let Some(t) = m.sig.entries[i].result.clone() {
            m.require(body, t, f.body.span)
        } else {
            m.flows[m.returns[i]] = Flow::Join(vec![body])
        }
    }
    m.locals.clear();
    m.visit(&module.root)?;
    let span = module.root.span;
    let grounded = m.propagate_sources(span)?;
    let unsupported = |i: usize| {
        let n = m.returns[i];
        m.sources[n].is_empty() || !grounded[n]
    };
    // Report the recursive definition rather than a forwarding helper
    // whose result depends on the same cycle, in either declaration order.
    let recursive = m.calls.iter().find_map(|&(i, site)| {
        let body = module.functions[i].body.span;
        (unsupported(i)
            && body.start.offset <= site.start.offset
            && site.end.offset <= body.end.offset)
            .then_some(i)
    });
    if let Some(i) = recursive.or_else(|| (0..m.returns.len()).find(|&i| unsupported(i))) {
        return Err(module.functions[i].name.span.error(
            "check",
            "unknown_result",
            "recursive return needs an annotation",
        ));
    }
    m.emit(span)?;
    let status = m.sys.solve();
    if status == Err(Failure::Limit) {
        return Err(limit(span));
    }
    if status == Err(Failure::Conflict) && m.sig.conflict.is_none() {
        m.check_arguments()?;
        // Replay only concrete signatures for structured operand diagnostics.
        // Never allow a locally valid tree to override a global contradiction.
        let mut conflict = span.error("check", "operand_type", "incompatible constraints");
        let involved = m.sys.conflicting_variables();
        for (i, f) in module.functions.iter().enumerate() {
            if m.vars[i].iter().any(|&v| involved[v])
                || m.sources[m.returns[i]].iter().any(|x| involved[x.0])
            {
                let sites = m
                    .calls
                    .iter()
                    .filter(|(k, _)| *k == i)
                    .map(|(_, s)| *s)
                    .collect::<Vec<_>>();
                let mut message = format!(
                    "incompatible constraints on {} declared at {}:{}",
                    f.name.text, f.name.span.start.line, f.name.span.start.column
                );
                for site in sites.iter().take(8) {
                    message.push_str(&format!(
                        ", call at {}:{}",
                        site.start.line, site.start.column
                    ));
                }
                conflict =
                    sites
                        .last()
                        .unwrap_or(&f.name.span)
                        .error("check", "operand_type", message);
                if !sites.is_empty()
                    && f.params
                        .iter()
                        .zip(&m.vars[i])
                        .any(|(p, &v)| p.annotation.is_none() && involved[v])
                {
                    return Err(conflict);
                }
                break;
            }
        }
        m.sig.conflict = Some(conflict);
    }
    for (i, f) in module.functions.iter().enumerate() {
        for (j, p) in f.params.iter().enumerate() {
            let d = m.sys.domains[m.vars[i][j]];
            if d.count_ones() != 1 {
                if let Some(d) = m.sig.conflict.take() {
                    return Err(d);
                }
                let choices = bits(d)
                    .map(|k| ty(k).to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(p.name.span.error(
                    "check",
                    "ambiguous_parameter",
                    format!("annotate {}: supported types are {choices}", p.name.text),
                ));
            }
            m.sig.entries[i].params[j] = Some(ty(d.trailing_zeros() as ValueId));
        }
    }
    let mut changed = false;
    for &(offset, v) in &m.digits {
        if m.sys.domains[v].count_ones() > 1 {
            changed = true;
            m.sys.domains[v] = mask(&Number)
        }
        if m.sys.domains[v] == mask(&Int) {
            m.sig.exact.insert(offset);
        }
    }
    if changed
        && let Err(e) = if m.sig.conflict.is_some() {
            m.sys.solve_remaining()
        } else {
            m.sys.solve()
        }
    {
        if e == Failure::Limit {
            return Err(limit(span));
        }
        if let Some(d) = m.sig.conflict.take() {
            return Err(d);
        }
        return Err(span.error(
            "check",
            "ambiguous_literal",
            "literal choices require an annotation",
        ));
    }
    for (i, f) in module.functions.iter().enumerate() {
        let mut result = None::<Type>;
        for x in m.inputs(m.returns[i], span)? {
            let d = m.sys.domains[x.0];
            if d.count_ones() != 1 {
                if let Some(d) = m.sig.conflict.take() {
                    return Err(d);
                }
                return Err(f
                    .name
                    .span
                    .error("check", "ambiguous_result", "multiple results"));
            }
            if let Some(t) = x.eval(d.trailing_zeros() as ValueId) {
                result = Some(result.map_or_else(|| ty(t), |r| r.join(&ty(t))))
            }
        }
        if result.is_none() {
            if let Some(d) = m.sig.conflict.take() {
                return Err(d);
            }
            return Err(f
                .name
                .span
                .error("check", "unknown_result", "recursive return"));
        }
        m.sig.entries[i].result = result;
    }
    Ok(m.sig)
}
