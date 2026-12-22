//! Infer each declaration from its body. A call imports a signature in one
//! direction only. The verifier then checks every operation with fixed types.
use crate::{
    Diagnostic, Type,
    check::annotation,
    lexer::Kind,
    parser::{Form, Module, Syntax},
};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(PartialEq, Clone)]
pub struct Signature {
    pub params: Vec<Option<Type>>,
    pub result: Option<Type>,
}

#[derive(Default)]
pub struct Signatures<'a> {
    pub names: HashMap<&'a str, usize>,
    pub entries: Vec<Signature>,
    pub exact: HashSet<usize>,
}

// A value can carry both known alternatives and unresolved contextual
// operands. Only value positions forward the latter to an enclosing context.
#[derive(Default)]
struct Term {
    known: Option<Type>,
    params: Vec<usize>,
    // A numeric context selects floating remainder. Integer remainder
    // produces a checked result, never an Int.
    remainder_params: Vec<usize>,
    digits: Vec<usize>,
    pending: bool,
    defaults: bool,
}

impl Term {
    fn fixed(ty: Type) -> Self {
        Self {
            known: Some(ty),
            ..Self::default()
        }
    }

    fn merge(&mut self, other: Self) {
        if let Some(ty) = other.known {
            self.known = Some(
                self.known
                    .as_ref()
                    .map_or_else(|| ty.clone(), |t| t.join(&ty)),
            );
        }
        self.params.extend(other.params);
        self.remainder_params.extend(other.remainder_params);
        self.digits.extend(other.digits);
        self.pending |= other.pending;
        self.defaults |= other.defaults;
    }

    // Only independent integer literals default. In particular x + 1
    // cannot supply Number as evidence about x.
    fn finish(mut self) -> Option<Type> {
        if self.defaults {
            self.merge(Self::fixed(Type::Number));
        }
        self.known
    }
}

struct Context<'a, 's> {
    signatures: &'s Signatures<'a>,
    params: Vec<Option<Type>>,
    locals: Vec<(&'a str, Option<Type>)>,
    exact: HashSet<usize>,
    callees: HashSet<usize>,
}

impl<'a, 's> Context<'a, 's> {
    fn new(signatures: &'s Signatures<'a>, params: Vec<Option<Type>>) -> Self {
        Self {
            signatures,
            params,
            locals: Vec::new(),
            exact: HashSet::new(),
            callees: HashSet::new(),
        }
    }

    fn require(&mut self, term: &Term, ty: &Type) {
        for &slot in &term.params {
            self.params[slot].get_or_insert_with(|| ty.clone());
        }
        if *ty == Type::Number {
            for &slot in &term.remainder_params {
                self.params[slot].get_or_insert(Type::Number);
            }
        }
        if *ty == Type::Int {
            self.exact.extend(&term.digits);
        }
    }

    fn visit(&mut self, node: &Syntax<'a>) -> Result<Term, Diagnostic> {
        use Type::*;
        let name = node.token.text;
        let base = self.locals.len();
        match node.form {
            Form::Variable => {
                let Some(slot) = self.locals.iter().rposition(|(n, _)| *n == name) else {
                    return Err(node.span.error(
                        "check",
                        "unknown_variable",
                        format!("unknown variable {name}"),
                    ));
                };
                if slot < self.params.len() {
                    return Ok(self.params[slot].clone().map_or_else(
                        || Term {
                            params: vec![slot],
                            ..Term::default()
                        },
                        Term::fixed,
                    ));
                }
                return Ok(self.locals[slot].1.clone().map_or_else(
                    || Term {
                        pending: true,
                        ..Term::default()
                    },
                    Term::fixed,
                ));
            }
            Form::Binding {
                annotation: hint, ..
            } => {
                let init = self.visit(&node.children[0])?;
                let ty = if let Some(token) = hint {
                    let ty = annotation(token)?;
                    self.require(&init, &ty);
                    Some(ty)
                } else {
                    init.finish()
                };
                self.locals.push((name, ty));
                return Ok(Term::default());
            }
            Form::For(variable) => {
                let source = self.visit(&node.children[0])?;
                self.require(&source, &Range);
                self.locals.push((variable.text, Some(Int)));
                let body = self.visit(&node.children[1])?;
                self.locals.truncate(base);
                return Ok(loop_result(body));
            }
            Form::Plain | Form::Not => {}
        }
        let mut args = node
            .children
            .iter()
            .map(|child| self.visit(child))
            .collect::<Result<Vec<_>, _>>()?;
        self.locals.truncate(base);
        let last = |args: &mut Vec<Term>| args.pop().unwrap_or_else(|| Term::fixed(Unit));
        if matches!(node.form, Form::Not) {
            self.require(&args[0], &Boolean);
            return Ok(Term::fixed(Boolean));
        }
        if let Some(&index) = self.signatures.names.get(name) {
            self.callees.insert(index);
            let signature = &self.signatures.entries[index];
            for (arg, ty) in args.iter().zip(&signature.params) {
                if let Some(ty) = ty {
                    self.require(arg, ty);
                }
            }
            return Ok(signature.result.clone().map_or_else(
                || Term {
                    pending: true,
                    ..Term::default()
                },
                Term::fixed,
            ));
        }
        Ok(match name {
            "(" | "debug" | "{" | "let" => last(&mut args),
            "if" => {
                let mut result = last(&mut args);
                for (i, term) in args.into_iter().enumerate() {
                    if i % 2 == 0 {
                        self.require(&term, &Boolean);
                    } else {
                        result.merge(term);
                    }
                }
                result
            }
            "while" => {
                self.require(&args[0], &Boolean);
                loop_result(last(&mut args))
            }
            ":=" => {
                let value = last(&mut args);
                let target = last(&mut args);
                if let Some(ty) = &target.known {
                    self.require(&value, ty);
                }
                target
            }
            "!" => match last(&mut args).finish() {
                Some(Conversion | Division) => Term::fixed(Int),
                Some(SteppedRange) => Term::fixed(Range),
                Some(Line) => Term::fixed(String),
                _ => Term {
                    pending: true,
                    ..Term::default()
                },
            },
            "true" | "false" => Term::fixed(Boolean),
            "readLine" => Term::fixed(Line),
            "print" => Term::fixed(Unit),
            "@" | "@@" => Term::fixed(String),
            "&" | "|" | "/" | "^" | "Int" | "Number" | "range" | "div" => {
                let (input, output) = match name {
                    "&" | "|" => (Boolean, Boolean),
                    "/" | "^" => (Number, Number),
                    "Int" => (Number, Conversion),
                    "Number" => (Int, Number),
                    "div" => (Int, Division),
                    _ => (Int, if args.len() == 3 { SteppedRange } else { Range }),
                };
                for arg in &args {
                    self.require(arg, &input);
                }
                Term::fixed(output)
            }
            "+" | "-" | "*" | "%" | "==" | "!=" | "<" | "<=" | ">" | ">=" => {
                // A single Int branch cannot give its siblings an Int context.
                // The other operand, or an enclosing annotation, can do so.
                let exact_operand = args
                    .iter()
                    .any(|arg| arg.known == Some(Int) && !arg.defaults);
                let mut operands = Term::default();
                for arg in args {
                    operands.merge(arg);
                }
                // Unlike separate conditional branches, matching operands
                // depend on one another before literal defaulting.
                if !operands.remainder_params.is_empty() && !matches!(name, "==" | "!=") {
                    self.require(&operands, &Number);
                }
                operands.defaults &= operands.params.is_empty() && !operands.pending;
                if let Some(ty) = &operands.known
                    && (*ty != Int || exact_operand)
                {
                    self.require(&operands, ty);
                    operands = Term::fixed(ty.clone());
                }
                match name {
                    "+" | "-" | "*" => operands,
                    "%" if operands.known.is_none() && !operands.params.is_empty() => Term {
                        remainder_params: operands.params,
                        pending: true,
                        ..Term::default()
                    },
                    "%" => match operands.finish() {
                        Some(Int) => Term::fixed(Division),
                        Some(Number) => Term::fixed(Number),
                        _ => Term {
                            pending: true,
                            ..Term::default()
                        },
                    },
                    _ => Term::fixed(Boolean),
                }
            }
            _ => match node.token.kind {
                Kind::Number(_) if name.bytes().all(|c| c.is_ascii_digit()) => Term {
                    digits: vec![node.token.span.start.offset],
                    defaults: true,
                    ..Term::default()
                },
                Kind::Number(_) => Term::fixed(Number),
                Kind::Text(_) => Term::fixed(String),
                _ => {
                    return Err(node.token.span.error(
                        "check",
                        "unknown_function",
                        format!("unknown function {name}"),
                    ));
                }
            },
        })
    }
}

fn loop_result(body: Term) -> Term {
    Term::fixed(body.finish().map_or(Type::Unit, |ty| ty.join(&Type::Unit)))
}

pub fn infer<'a>(module: &Module<'a>) -> Result<Signatures<'a>, Diagnostic> {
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
            params.push(p.annotation.map(annotation).transpose()?);
        }
        signatures.entries.push(Signature {
            params,
            result: decl.result.map(annotation).transpose()?,
        });
    }

    // Start recursive results at the empty set. When a signature grows,
    // revisit its callers, including the declaration itself for recursion.
    let count = module.functions.len();
    let mut callers = vec![HashSet::new(); count];
    let mut queued = vec![true; count];
    let mut queue: VecDeque<_> = (0..count).collect();
    while let Some(i) = queue.pop_front() {
        queued[i] = false;
        let decl = &module.functions[i];
        let old = &signatures.entries[i];
        let mut ctx = Context::new(&signatures, old.params.clone());
        ctx.locals
            .extend(decl.params.iter().map(|p| (p.name.text, None)));
        let body = ctx.visit(&decl.body)?;
        let result = if let Some(token) = decl.result {
            let ty = annotation(token)?;
            ctx.require(&body, &ty);
            Some(ty)
        } else {
            match (&old.result, body.finish()) {
                (Some(prev), Some(next)) => Some(prev.join(&next)),
                (_, next) => next.or_else(|| old.result.clone()),
            }
        };
        for callee in ctx.callees {
            callers[callee].insert(i);
        }
        let next = Signature {
            params: ctx.params,
            result,
        };
        if next != *old {
            signatures.entries[i] = next;
            for &caller in callers[i].iter().chain([&i]) {
                if !queued[caller] {
                    queued[caller] = true;
                    queue.push_back(caller);
                }
            }
        } else {
            signatures.exact.extend(ctx.exact);
        }
    }
    let mut entry = Context::new(&signatures, Vec::new());
    entry.visit(&module.root)?;
    signatures.exact.extend(entry.exact);
    Ok(signatures)
}
