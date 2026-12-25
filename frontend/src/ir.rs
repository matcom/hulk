//! Postorder avoids imposing a JSON nesting limit on generated continuations.
use crate::{Error, Result, Span, check::Ty};
use hulk_core::{Arm, Constant, Expr, Params, Program, Type};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub inputs: Params,
    pub result: Type,
    pub terms: Vec<Term>,
}

#[derive(Serialize, Deserialize)]
pub struct Lowered {
    pub functions: Vec<Function>,
    pub source_type: Ty,
    pub data: Vec<hulk_core::Data>,
    pub entry: Type,
    pub constants: Vec<(String, Constant)>,
    pub terms: Vec<Term>,
    pub failure_sites: std::collections::BTreeMap<String, Span>,
}

#[derive(Serialize, Deserialize)]
#[serde(try_from = "SavedCheck")]
pub struct Checked {
    #[serde(skip)]
    pub program: hulk_core::Verified,
    pub core: Lowered,
    pub types: Vec<Type>,
}

#[derive(Deserialize)]
struct SavedCheck {
    core: Lowered,
    types: Vec<Type>,
}

impl TryFrom<SavedCheck> for Checked {
    type Error = &'static str;
    fn try_from(saved: SavedCheck) -> std::result::Result<Self, Self::Error> {
        let checked = saved.core.verify().map_err(|_| "invalid Core program")?;
        if checked.types != saved.types {
            return Err("inconsistent Core types");
        }
        Ok(checked)
    }
}

#[derive(Serialize, Deserialize)]
pub struct Term {
    pub origin: Span,
    pub form: Form,
}
#[derive(Serialize, Deserialize)]
pub enum Form {
    Ref(String, Vec<Type>),
    Lambda(Params, Type),
    Apply(usize),
    Construct(String, Vec<Type>, usize),
    Match(Vec<(String, Vec<String>)>),
}

// Each fragment ends in one expression. The surrounding translation supplies
// the origin for generated terms, preserving more specific child origins.
pub struct Fragment(pub Vec<Term>);
impl Fragment {
    pub fn new(form: Form, children: Vec<Self>) -> Self {
        let mut terms = children.into_iter().flat_map(|x| x.0).collect::<Vec<_>>();
        terms.push(Term {
            form,
            origin: [usize::MAX; 2],
        });
        Self(terms)
    }
    pub fn locate(&mut self, span: Span) {
        for t in self.0.iter_mut().rev() {
            if t.origin[0] == usize::MAX {
                t.origin = span;
            }
        }
    }
    pub fn call(self, args: Vec<Self>) -> Self {
        Self::new(
            Form::Apply(args.len()),
            std::iter::once(self).chain(args).collect(),
        )
    }
    pub fn reference(name: String, args: Vec<Type>) -> Self {
        Self::new(Form::Ref(name, args), vec![])
    }
    pub fn lambda(params: Params, result: Type, body: Self) -> Self {
        Self::new(Form::Lambda(params, result), vec![body])
    }
    pub fn construct(name: String, args: Vec<Type>, fields: Vec<Self>) -> Self {
        Self::new(Form::Construct(name, args, fields.len()), fields)
    }
    pub fn cases(subject: Self, arms: Vec<Branch>) -> Self {
        let mut children = vec![subject];
        let mut labels = vec![];
        for Branch(name, names, body) in arms {
            labels.push((name, names));
            children.push(body);
        }
        Self::new(Form::Match(labels), children)
    }
}
pub struct Branch(pub String, pub Vec<String>, pub Fragment);

impl Lowered {
    // Same order as Core's type visitor. Each body has its own operand stack.
    fn bodies(&self) -> impl Iterator<Item = &[Term]> {
        self.functions
            .iter()
            .map(|f| f.terms.as_slice())
            .chain([self.terms.as_slice()])
    }

    pub fn all_terms(&self) -> impl Iterator<Item = &Term> {
        self.bodies().flatten()
    }

    // Each failure arm emits a reference to a constant immediately before each Fail.
    pub fn valid_sites(&self, text: &str) -> bool {
        let mut count = 0;
        for terms in self.bodies() {
            for (i, t) in terms.iter().enumerate() {
                if !matches!(&t.form,Form::Construct(name,_,_) if name=="Fail") {
                    continue;
                }
                count += 1;
                let Some(Term {
                    form: Form::Ref(id, _),
                    ..
                }) = i.checked_sub(1).and_then(|j| terms.get(j))
                else {
                    return false;
                };
                let Some((_, Constant::Text(message))) =
                    self.constants.iter().find(|(name, _)| name == id)
                else {
                    return false;
                };
                let Some(&[start, end]) = self.failure_sites.get(message) else {
                    return false;
                };
                let Some(token) = text.get(start..end) else {
                    return false;
                };
                if token.is_empty() || start < t.origin[0] || end > t.origin[1] {
                    return false;
                }
                let (line, col) = crate::location(text, start);
                let Some(detail) = message.strip_prefix(&format!("{line}:{col}: runtime ")) else {
                    return false;
                };
                let valid = match detail {
                    "zero_step: zero range step"
                    | "nonfinite_range: nonfinite range start"
                    | "nonfinite_range: nonfinite range end"
                    | "nonfinite_range: nonfinite range step" => t.origin == [start, end],
                    _ => token == "!" && detail.starts_with("empty_option: "),
                };
                if !valid {
                    return false;
                }
            }
        }
        count == self.failure_sites.len()
    }

    fn expression(terms: &[Term]) -> Result<Expr> {
        let mut stack: Vec<Expr> = vec![];
        for term in terms {
            let bad = Error::core(term.origin[0], "invalid_translation");
            let count = match &term.form {
                Form::Ref(..) => 0,
                Form::Lambda(..) => 1,
                Form::Apply(n) => n.checked_add(1).ok_or(bad)?,
                Form::Construct(_, _, n) => *n,
                Form::Match(arms) => arms.len() + 1,
            };
            let start = stack.len().checked_sub(count).ok_or(bad)?;
            let mut children = stack.split_off(start).into_iter();
            let e = match &term.form {
                Form::Ref(n, args) => Expr::Ref(n.clone(), args.clone()),
                Form::Lambda(params, t) => Expr::Lambda(
                    params.clone(),
                    t.clone(),
                    Box::new(children.next().ok_or(bad)?),
                ),
                Form::Apply(_) => {
                    Expr::Apply(Box::new(children.next().ok_or(bad)?), children.collect())
                }
                Form::Construct(n, args, _) => {
                    Expr::Construct(n.clone(), args.clone(), children.collect())
                }
                Form::Match(arms) => Expr::Match(
                    Box::new(children.next().ok_or(bad)?),
                    arms.iter()
                        .cloned()
                        .zip(children)
                        .map(|((n, names), body)| Arm(n, names, body))
                        .collect(),
                ),
            };
            stack.push(e);
        }
        if stack.len() != 1 {
            return Err(Error::core(0, "invalid_translation"));
        }
        Ok(stack.remove(0))
    }

    fn program(&self) -> Result<Program> {
        let mut program =
            Program::with_prelude(Self::expression(&self.terms)?, self.constants.clone());
        for f in &self.functions {
            program.functions.push(hulk_core::Function {
                name: f.name.clone(),
                params: vec![],
                inputs: f.inputs.clone(),
                result: f.result.clone(),
                body: Self::expression(&f.terms)?,
            });
        }
        for data in &self.data {
            if data.name.starts_with("$State")
                && data.params.len() >= 2
                && crate::translate::state_data(data.params.len()) == *data
            {
                continue;
            }
            let Ok(ty @ Ty::Union(_)) = Ty::try_from(data.name.clone()) else {
                return Err(Error::core(0, "invalid_translation"));
            };
            if ty.declaration() != *data {
                return Err(Error::core(0, "invalid_translation"));
            }
        }
        program.data = self.data.clone();
        Ok(program)
    }
    pub fn verify(self) -> Result<Checked> {
        let program = self.program()?;
        let mut types = vec![];
        let program = program
            .verify(&mut |t| types.push(t.clone()))
            .map_err(|_| {
                Error::core(
                    self.all_terms().nth(types.len()).map_or(0, |t| t.origin[0]),
                    "invalid_translation",
                )
            })?;
        if types.last() != Some(&self.entry) || self.entry != self.source_type.io() {
            return Err(Error::core(0, "wrong_entry_type"));
        }
        Ok(Checked {
            program,
            types,
            core: self,
        })
    }
}
