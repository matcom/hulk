use crate::prelude::NATIVES;
use crate::{Arm, Expr, Native, Params, Program, Type};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

pub(crate) type Env<'a> = Rc<Bindings<'a>>;

#[derive(Clone, Default)]
pub struct Bindings<'a> {
    pub(crate) values: HashMap<&'a str, Value<'a>>,
    pub(crate) params: &'a [String],
    pub(crate) args: Vec<Type>,
}

#[derive(Clone)]
pub enum Value<'a> {
    Number(hulk_number::Number),
    Range(hulk_number::Range),
    Index(hulk_number::Index),
    Text(Rc<str>),
    Tag(&'a str, Rc<[Value<'a>]>),
    Closure(&'a Params, &'a Expr, Env<'a>),
    Native(Native),
}

#[derive(Debug)]
pub enum ExecutionError {
    Static(String),
    Failure(String),
    Device(io::Error),
    Numeric(hulk_number::Error),
}

impl From<hulk_number::Error> for ExecutionError {
    fn from(error: hulk_number::Error) -> Self {
        Self::Numeric(error)
    }
}

impl std::fmt::Display for ExecutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Static(s) | Self::Failure(s) => f.write_str(s),
            Self::Numeric(e) => e.fmt(f),
            Self::Device(e) => e.fmt(f),
        }
    }
}

impl From<io::Error> for ExecutionError {
    fn from(error: io::Error) -> Self {
        Self::Device(error)
    }
}

// Each task consumes its operands from the value stack and leaves one result.
// Closures retain the enclosing type arguments for snapshot validation.
enum Task<'a> {
    Eval(&'a Expr, Env<'a>),
    Apply(usize),
    Construct(&'a str, usize),
    Select(&'a [Arm], Env<'a>),
}

impl<'a> Program {
    pub fn evaluate(&'a self) -> Result<Value<'a>, ExecutionError> {
        self.check().map_err(ExecutionError::Static)?;
        self.start()
    }

    pub(crate) fn start(&'a self) -> Result<Value<'a>, ExecutionError> {
        self.machine(vec![Task::Eval(&self.entry, Env::default())], vec![])
    }

    fn lookup(
        &'a self,
        n: &str,
        args: &[Type],
        env: &Env<'a>,
    ) -> Result<Value<'a>, ExecutionError> {
        if let Some(v) = env.values.get(n) {
            return Ok(v.clone());
        }
        if let Some(f) = self.function(n) {
            let args = args
                .iter()
                .map(|t| crate::check::subst(t, env.params, &env.args))
                .collect();
            let local = Bindings {
                values: HashMap::new(),
                params: &f.params,
                args,
            };
            return Ok(Value::Closure(&f.inputs, &f.body, Rc::new(local)));
        }
        if let Some(p) = &self.prelude {
            if let Some((_, c)) = p.constants.iter().find(|(k, _)| k == n) {
                return Ok(c.value());
            }
            if let Some(op) = NATIVES.iter().find(|op| op.name() == n) {
                return Ok(Value::Native(*op));
            }
        }
        Err(ExecutionError::Static(format!("missing capture {n}")))
    }

    fn machine(
        &'a self,
        mut tasks: Vec<Task<'a>>,
        mut stack: Vec<Value<'a>>,
    ) -> Result<Value<'a>, ExecutionError> {
        use Task::*;
        while let Some(task) = tasks.pop() {
            match task {
                Eval(expr, env) => match expr {
                    Expr::Ref(n, args) => stack.push(self.lookup(n, args, &env)?),
                    Expr::Lambda(params, _, body) => stack.push(Value::Closure(params, body, env)),
                    Expr::Apply(f, args) => {
                        tasks.push(Apply(args.len()));
                        tasks.extend(args.iter().rev().map(|e| Eval(e, env.clone())));
                        tasks.push(Eval(f, env));
                    }
                    Expr::Construct(n, _, fields) => {
                        tasks.push(Construct(n, fields.len()));
                        tasks.extend(fields.iter().rev().map(|e| Eval(e, env.clone())));
                    }
                    Expr::Match(e, arms) => {
                        tasks.push(Select(arms, env.clone()));
                        tasks.push(Eval(e, env));
                    }
                },
                Apply(count) => {
                    let args = stack.split_off(stack.len() - count);
                    match stack.pop() {
                        Some(Value::Closure(params, body, mut local)) if params.len() == count => {
                            Rc::make_mut(&mut local)
                                .values
                                .extend(params.iter().map(|(n, _)| n.as_str()).zip(args));
                            tasks.push(Eval(body, local));
                        }
                        Some(Value::Native(op)) => stack.push(op.apply(&args)?),
                        _ => return Err(ExecutionError::Static("invalid callee".into())),
                    }
                }
                Construct(n, count) => {
                    let fields = stack.split_off(stack.len() - count);
                    stack.push(Value::Tag(n, fields.into()));
                }
                Select(arms, mut local) => {
                    let Some(Value::Tag(n, fields)) = stack.pop() else {
                        return Err(ExecutionError::Static("invalid subject".into()));
                    };
                    let Some(Arm(_, names, body)) = arms
                        .iter()
                        .find(|arm| arm.0 == n && arm.1.len() == fields.len())
                    else {
                        return Err(ExecutionError::Static("invalid constructor".into()));
                    };
                    Rc::make_mut(&mut local)
                        .values
                        .extend(names.iter().map(String::as_str).zip(fields.iter().cloned()));
                    tasks.push(Eval(body, local));
                }
            }
        }
        let Some(value) = stack.pop() else {
            unreachable!("missing result")
        };
        debug_assert!(stack.is_empty());
        Ok(value)
    }

    /// Check the entire linked program before touching any device.
    pub fn execute<'b>(
        &'a self,
        input: &mut dyn BufRead,
        out: &'b mut dyn Write,
        err: &'b mut dyn Write,
    ) -> Result<Value<'a>, ExecutionError> {
        let ty = self.check().map_err(ExecutionError::Static)?;
        if self.prelude.is_none() || !matches!(ty,Type::Data(n,_) if n=="IO") {
            return Err(ExecutionError::Static(
                "execution requires Prelude IO[A]".into(),
            ));
        }
        let action = self.start()?;
        self.perform(action, input, out, err)
    }

    pub(crate) fn perform<'b>(
        &'a self,
        mut action: Value<'a>,
        input: &mut dyn BufRead,
        out: &'b mut dyn Write,
        err: &'b mut dyn Write,
    ) -> Result<Value<'a>, ExecutionError> {
        use Value::{Tag, Text};
        loop {
            let Tag(tag, fields) = action else {
                return Err(ExecutionError::Static("invalid IO value".into()));
            };
            action = match (tag, &*fields) {
                ("Done", [value]) => return Ok(value.clone()),
                ("Fail", [Text(s)]) => return Err(ExecutionError::Failure(s.to_string())),
                ("Read", [k]) => {
                    let mut line = String::new();
                    let option = if input.read_line(&mut line)? == 0 {
                        Tag("None", [].into())
                    } else {
                        if line.ends_with('\n') {
                            line.pop();
                            if line.ends_with('\r') {
                                line.pop();
                            }
                        }
                        Tag("Some", [Text(line.into())].into())
                    };
                    self.machine(vec![Task::Apply(1)], vec![k.clone(), option])?
                }
                ("Write", [Tag(channel, fields), Text(s), k])
                    if fields.is_empty() && matches!(*channel, "Stdout" | "Stderr") =>
                {
                    let dest = if *channel == "Stdout" {
                        &mut *out
                    } else {
                        &mut *err
                    };
                    writeln!(dest, "{s}")?;
                    dest.flush()?;
                    self.machine(vec![Task::Apply(0)], vec![k.clone()])?
                }
                _ => return Err(ExecutionError::Static("invalid action".into())),
            };
        }
    }
}
