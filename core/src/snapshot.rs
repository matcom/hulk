//! Portable values for a particular checked program. Code indices enumerate
//! function bodies and lambdas in program order, including the fixed Prelude.
use crate::{Arm, ExecutionError, Expr, Native, Params, Program, Value, eval::Env};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, Write};
use std::rc::Rc;

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    root: usize,
    values: Vec<Saved>,
    environments: Vec<BTreeMap<String, usize>>,
}

#[derive(Serialize, Deserialize)]
enum Saved {
    Number(#[serde(with = "crate::binary64")] f64),
    Text(String),
    Tag { name: String, fields: Vec<usize> },
    Closure { code: usize, environment: usize },
    Native(Native),
}

type Code<'a> = (&'a Params, &'a Expr);

/// Own the code so it cannot change between verification and execution.
pub struct Verified(Program);

impl Program {
    pub fn verify(self, visit: &mut impl FnMut(&crate::Type)) -> Result<Verified, String> {
        self.check_with(visit)?;
        Ok(Verified(self))
    }
}
impl Verified {
    pub fn into_program(self) -> Program {
        self.0
    }
    fn code(&self) -> Vec<Code<'_>> {
        fn visit<'a>(e: &'a Expr, code: &mut Vec<Code<'a>>) {
            match e {
                Expr::Ref(..) => (),
                Expr::Lambda(p, _, body) => {
                    code.push((p, body));
                    visit(body, code);
                }
                Expr::Apply(f, args) => {
                    visit(f, code);
                    for x in args {
                        visit(x, code);
                    }
                }
                Expr::Construct(_, _, fields) => {
                    for x in fields {
                        visit(x, code);
                    }
                }
                Expr::Match(e, arms) => {
                    visit(e, code);
                    for Arm(_, _, x) in arms {
                        visit(x, code);
                    }
                }
            }
        }
        let mut code = vec![];
        for f in self
            .0
            .functions
            .iter()
            .chain(self.0.prelude.iter().flat_map(|p| &p.functions))
        {
            code.push((&f.inputs, &f.body));
            visit(&f.body, &mut code);
        }
        visit(&self.0.entry, &mut code);
        code
    }

    pub fn pending(&self) -> Result<Snapshot, String> {
        let action = self.0.start()?;
        self.snapshot(&action)
    }

    pub fn snapshot(&self, value: &Value<'_>) -> Result<Snapshot, String> {
        let code = self
            .code()
            .iter()
            .enumerate()
            .map(|(i, (_, body))| (std::ptr::from_ref(*body), i))
            .collect();
        let mut writer = Writer {
            code,
            ..Default::default()
        };
        let root = writer.save(value)?;
        Ok(Snapshot {
            root,
            values: writer.values,
            environments: writer.environments,
        })
    }

    /// Restore the continuation without evaluating the entry expression.
    pub fn resume<'a>(
        &'a self,
        saved: &'a Snapshot,
        input: &mut dyn BufRead,
        out: &mut dyn Write,
        err: &mut dyn Write,
    ) -> Result<Value<'a>, ExecutionError> {
        let action = saved
            .restore(&self.code())
            .map_err(ExecutionError::Static)?;
        self.0.perform(action, input, out, err)
    }
}

// Rc identity is used only while writing. Sorted bindings determine the
// order of first visits, so no address or hash iteration order leaks out.
#[derive(Default)]
struct Writer {
    code: HashMap<*const Expr, usize>,
    env_ids: HashMap<*const (), usize>,
    closures: HashMap<(usize, usize), usize>,
    tags: HashMap<*const (), usize>,
    environments: Vec<BTreeMap<String, usize>>,
    values: Vec<Saved>,
}
impl Writer {
    fn save(&mut self, v: &Value<'_>) -> Result<usize, String> {
        let node = match v {
            Value::Number(x) => Saved::Number(*x),
            Value::Text(s) => Saved::Text(s.to_string()),
            Value::Native(n) => Saved::Native(*n),
            Value::Tag(name, fields) => {
                let key = Rc::as_ptr(fields).cast();
                if let Some(id) = self.tags.get(&key) {
                    return Ok(*id);
                }
                let fields = fields
                    .iter()
                    .map(|x| self.save(x))
                    .collect::<Result<_, _>>()?;
                self.tags.insert(key, self.values.len());
                Saved::Tag {
                    name: name.to_string(),
                    fields,
                }
            }
            Value::Closure(_, body, env) => {
                let code = *self
                    .code
                    .get(&std::ptr::from_ref(*body))
                    .ok_or("foreign closure")?;
                let key = Rc::as_ptr(env).cast();
                let environment = if let Some(id) = self.env_ids.get(&key) {
                    *id
                } else {
                    let mut bindings = BTreeMap::new();
                    for (name, value) in env.iter().collect::<BTreeMap<_, _>>() {
                        bindings.insert(name.to_string(), self.save(value)?);
                    }
                    let id = self.environments.len();
                    self.environments.push(bindings);
                    self.env_ids.insert(key, id);
                    id
                };
                if let Some(id) = self.closures.get(&(code, environment)) {
                    return Ok(*id);
                }
                self.closures.insert((code, environment), self.values.len());
                Saved::Closure { code, environment }
            }
        };
        self.values.push(node);
        Ok(self.values.len() - 1)
    }
}

impl Snapshot {
    fn restore<'a>(&'a self, code: &[Code<'a>]) -> Result<Value<'a>, String> {
        let mut values: Vec<Value<'a>> = vec![];
        let mut envs: Vec<Option<Env<'a>>> = vec![None; self.environments.len()];
        for saved in &self.values {
            // Fields and captures must point backwards. This also excludes cycles.
            let get = |i: &usize| values.get(*i).cloned().ok_or("invalid value reference");
            let value = match saved {
                Saved::Number(n) => Value::Number(*n),
                Saved::Text(s) => Value::Text(s.as_str().into()),
                Saved::Native(n) => Value::Native(*n),
                Saved::Tag { name, fields } => Value::Tag(
                    name,
                    fields
                        .iter()
                        .map(get)
                        .collect::<Result<Vec<_>, _>>()?
                        .into(),
                ),
                Saved::Closure {
                    code: i,
                    environment: id,
                } => {
                    let &(p, body) = code.get(*i).ok_or("invalid closure code")?;
                    let slot = envs.get_mut(*id).ok_or("invalid environment")?;
                    if slot.is_none() {
                        let mut env = HashMap::new();
                        for (name, index) in &self.environments[*id] {
                            env.insert(name.as_str(), get(index)?);
                        }
                        *slot = Some(Rc::new(env));
                    }
                    Value::Closure(p, body, slot.clone().ok_or("missing environment")?)
                }
            };
            values.push(value);
        }
        if envs.iter().any(Option::is_none) {
            return Err("unused environment".into());
        }
        values
            .get(self.root)
            .cloned()
            .ok_or_else(|| "invalid root".into())
    }
}
