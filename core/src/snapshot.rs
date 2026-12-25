//! Portable values for a particular checked program. Code indices enumerate
//! function bodies and lambdas in program order, including the fixed Prelude.
use crate::{
    Arm, ExecutionError, Expr, Native, Params, Program, Type, Value,
    check::{Scope, subst},
    eval::Bindings,
    eval::Env,
};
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
    Number(hulk_number::Number),
    Range(hulk_number::Range),
    Index(hulk_number::Index),
    Text(String),
    Tag {
        name: String,
        fields: Vec<usize>,
    },
    Closure {
        code: usize,
        environment: usize,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        args: Vec<Type>,
    },
    Native(Native),
}

struct Code<'a> {
    inputs: &'a Params,
    body: &'a Expr,
    params: &'a [String],
    result: &'a Type,
}

/// Own the code so it cannot change between verification and execution.
pub struct Verified {
    program: Program,
    entry: Type,
    // Same preorder as code(): each global function followed by its lambdas.
    captures: Vec<Scope>,
}

impl Program {
    pub fn verify(self, visit: &mut impl FnMut(&crate::Type)) -> Result<Verified, String> {
        let mut captures = vec![];
        let entry = self.check_with(visit, &mut |scope| captures.push(scope.clone()))?;
        Ok(Verified {
            program: self,
            entry,
            captures,
        })
    }
}
impl Verified {
    pub fn into_program(self) -> Program {
        self.program
    }
    fn code(&self) -> Vec<Code<'_>> {
        fn visit<'a>(e: &'a Expr, params: &'a [String], code: &mut Vec<Code<'a>>) {
            match e {
                Expr::Ref(..) => (),
                Expr::Lambda(inputs, result, body) => {
                    code.push(Code {
                        inputs,
                        body,
                        params,
                        result,
                    });
                    visit(body, params, code);
                }
                Expr::Apply(f, args) => {
                    visit(f, params, code);
                    for x in args {
                        visit(x, params, code);
                    }
                }
                Expr::Construct(_, _, fields) => {
                    for x in fields {
                        visit(x, params, code);
                    }
                }
                Expr::Match(e, arms) => {
                    visit(e, params, code);
                    for Arm(_, _, x) in arms {
                        visit(x, params, code);
                    }
                }
            }
        }
        let mut code = vec![];
        for f in self
            .program
            .functions
            .iter()
            .chain(self.program.prelude.iter().flat_map(|p| &p.functions))
        {
            code.push(Code {
                inputs: &f.inputs,
                body: &f.body,
                params: &f.params,
                result: &f.result,
            });
            visit(&f.body, &f.params, &mut code);
        }
        visit(&self.program.entry, &[], &mut code);
        code
    }

    pub fn pending(&self) -> Result<Snapshot, ExecutionError> {
        let action = self.program.start()?;
        self.snapshot(&action).map_err(ExecutionError::Static)
    }

    pub fn snapshot(&self, value: &Value<'_>) -> Result<Snapshot, String> {
        let code = self
            .code()
            .iter()
            .enumerate()
            .map(|(i, slot)| (std::ptr::from_ref(slot.body), i))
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
        let code = self.code();
        saved
            .validate(self, &code)
            .map_err(ExecutionError::Static)?;
        let action = saved.restore(&code).map_err(ExecutionError::Static)?;
        self.program.perform(action, input, out, err)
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
    texts: HashMap<*const (), usize>,
    environments: Vec<BTreeMap<String, usize>>,
    values: Vec<Saved>,
}
impl Writer {
    fn save(&mut self, v: &Value<'_>) -> Result<usize, String> {
        let node = match v {
            Value::Number(x) => Saved::Number(x.clone()),
            Value::Range(x) => Saved::Range(x.clone()),
            Value::Index(x) => Saved::Index(x.clone()),
            Value::Text(s) => {
                let key = Rc::as_ptr(s).cast();
                if let Some(id) = self.texts.get(&key) {
                    return Ok(*id);
                }
                self.texts.insert(key, self.values.len());
                Saved::Text(s.to_string())
            }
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
                    for (name, value) in env.values.iter().collect::<BTreeMap<_, _>>() {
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
                Saved::Closure {
                    code,
                    environment,
                    args: env.args.clone(),
                }
            }
        };
        self.values.push(node);
        Ok(self.values.len() - 1)
    }
}

impl Snapshot {
    // A snapshot is a DAG in postorder. Propagating the verified entry type
    // backwards checks every use of a shared value before any device is touched.
    fn validate(&self, checked: &Verified, code: &[Code<'_>]) -> Result<(), String> {
        if checked.program.prelude.is_none() || !matches!(&checked.entry,Type::Data(n,_) if n=="IO")
        {
            return Err("expected Prelude action".into());
        }
        let mut expected = vec![None; self.values.len()];
        *expected.get_mut(self.root).ok_or("invalid root")? = Some(checked.entry.clone());
        for (i, saved) in self.values.iter().enumerate().rev() {
            let ty = expected[i].take().ok_or("unreachable value")?;
            let mut require = |id: usize, t: Type| -> Result<(), String> {
                let slot = expected[..i].get_mut(id).ok_or("invalid value reference")?;
                if slot.as_ref().is_some_and(|prev| *prev != t) {
                    return Err("incompatible shared value".into());
                }
                *slot = Some(t);
                Ok(())
            };
            match (saved, &ty) {
                (Saved::Number(_), _) if ty == Type::named("Number") => (),
                (Saved::Range(_), _) if ty == Type::named("Range") => (),
                (Saved::Index(_), _) if ty == Type::named("Index") => (),
                (Saved::Text(_), _) if ty == Type::named("String") => (),
                (Saved::Native(op), _) if ty == op.ty() => (),
                (Saved::Tag { name, fields }, Type::Data(n, args)) => {
                    let data = checked
                        .program
                        .types()
                        .find(|d| d.name == *n)
                        .ok_or("invalid tag type")?;
                    let (_, types) = data
                        .constructors
                        .iter()
                        .find(|(k, _)| k == name)
                        .ok_or("invalid constructor")?;
                    if fields.len() != types.len() {
                        return Err("invalid field count".into());
                    }
                    for (&id, t) in fields.iter().zip(types) {
                        require(id, subst(t, &data.params, args))?;
                    }
                }
                (
                    Saved::Closure {
                        code: index,
                        environment,
                        args,
                    },
                    Type::Arrow(inputs, output),
                ) => {
                    let slot = code.get(*index).ok_or("invalid closure code")?;
                    if args.len() != slot.params.len() {
                        return Err("invalid closure type arity".into());
                    }
                    for arg in args {
                        checked.program.validate(arg, &[])?;
                    }
                    let instance = |t: &Type| subst(t, slot.params, args);
                    if !slot
                        .inputs
                        .iter()
                        .map(|(_, t)| instance(t))
                        .eq(inputs.iter().cloned())
                        || instance(slot.result) != **output
                    {
                        return Err("invalid closure signature".into());
                    }
                    let scope = checked.captures.get(*index).ok_or("missing scope")?;
                    let env = self
                        .environments
                        .get(*environment)
                        .ok_or("invalid environment")?;
                    if scope.len() != env.len() {
                        return Err("invalid environment size".into());
                    }
                    for (name, t) in scope {
                        require(*env.get(name).ok_or("missing capture")?, instance(t))?;
                    }
                }
                _ => return Err("invalid action value".into()),
            }
        }
        Ok(())
    }

    fn restore<'a>(&'a self, code: &[Code<'a>]) -> Result<Value<'a>, String> {
        let mut values: Vec<Value<'a>> = vec![];
        let mut envs: Vec<Option<Env<'a>>> = vec![None; self.environments.len()];
        for saved in &self.values {
            // Fields and captures must point backwards. This also excludes cycles.
            let get = |i: &usize| values.get(*i).cloned().ok_or("invalid value reference");
            let value = match saved {
                Saved::Number(n) => Value::Number(n.clone()),
                Saved::Range(n) => Value::Range(n.clone()),
                Saved::Index(n) => Value::Index(n.clone()),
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
                    args,
                } => {
                    let function = code.get(*i).ok_or("invalid closure code")?;
                    let slot = envs.get_mut(*id).ok_or("invalid environment")?;
                    if slot.is_none() {
                        let mut env = HashMap::new();
                        for (name, index) in &self.environments[*id] {
                            env.insert(name.as_str(), get(index)?);
                        }
                        *slot = Some(Rc::new(Bindings {
                            values: env,
                            params: function.params,
                            args: args.clone(),
                        }));
                    }
                    let local = slot.clone().ok_or("missing environment")?;
                    if local.params != function.params || local.args != *args {
                        return Err("inconsistent environment".into());
                    }
                    Value::Closure(function.inputs, function.body, local)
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
