use crate::prelude::NATIVES;
use crate::{Arm, Expr, Native, Params, Program, Type};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

type Env<'a> = Rc<HashMap<&'a str, Value<'a>>>;

#[derive(Clone)]
pub enum Value<'a> {
    Number(f64),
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
}

impl From<io::Error> for ExecutionError {
    fn from(error: io::Error) -> Self {
        Self::Device(error)
    }
}

// Each task consumes its operands from the value stack and leaves one result.
// Runtime values carry no type arguments after checking.
enum Task<'a> {
    Eval(&'a Expr, Env<'a>),
    Apply(usize),
    Construct(&'a str, usize),
    Select(&'a [Arm], Env<'a>),
}

impl<'a> Program {
    pub fn evaluate(&'a self) -> Result<Value<'a>, String> {
        self.check()?;
        Ok(self.start())
    }

    fn start(&'a self) -> Value<'a> {
        self.machine(vec![Task::Eval(&self.entry, Env::default())], vec![])
    }

    fn lookup(&'a self, n: &str, env: &Env<'a>) -> Value<'a> {
        if let Some(v) = env.get(n) {
            return v.clone();
        }
        if let Some(f) = self.function(n) {
            return Value::Closure(&f.inputs, &f.body, Env::default());
        }
        if let Some(p) = &self.prelude {
            if let Some((_, c)) = p.constants.iter().find(|(k, _)| k == n) {
                return c.value();
            }
            if let Some(op) = NATIVES.iter().find(|op| op.name() == n) {
                return Value::Native(*op);
            }
        }
        unreachable!("checked reference")
    }

    fn machine(&'a self, mut tasks: Vec<Task<'a>>, mut stack: Vec<Value<'a>>) -> Value<'a> {
        use Task::*;
        while let Some(task) = tasks.pop() {
            match task {
                Eval(expr, env) => match expr {
                    Expr::Ref(n, _) => stack.push(self.lookup(n, &env)),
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
                        Some(Value::Closure(params, body, mut local)) => {
                            Rc::make_mut(&mut local)
                                .extend(params.iter().map(|(n, _)| n.as_str()).zip(args));
                            tasks.push(Eval(body, local));
                        }
                        Some(Value::Native(op)) => stack.push(op.apply(&args)),
                        _ => unreachable!("checked callee"),
                    }
                }
                Construct(n, count) => {
                    let fields = stack.split_off(stack.len() - count);
                    stack.push(Value::Tag(n, fields.into()));
                }
                Select(arms, mut local) => {
                    let Some(Value::Tag(n, fields)) = stack.pop() else {
                        unreachable!("checked subject")
                    };
                    let Some(Arm(_, names, body)) = arms.iter().find(|arm| arm.0 == n) else {
                        unreachable!("exhaustive match")
                    };
                    Rc::make_mut(&mut local)
                        .extend(names.iter().map(String::as_str).zip(fields.iter().cloned()));
                    tasks.push(Eval(body, local));
                }
            }
        }
        let Some(value) = stack.pop() else {
            unreachable!("missing result")
        };
        debug_assert!(stack.is_empty());
        value
    }

    /// Check the entire linked program before touching any device.
    pub fn execute<'b>(
        &'a self,
        input: &mut dyn BufRead,
        out: &'b mut dyn Write,
        err: &'b mut dyn Write,
    ) -> Result<Value<'a>, ExecutionError> {
        use Value::{Tag, Text};
        let ty = self.check().map_err(ExecutionError::Static)?;
        if self.prelude.is_none() || !matches!(ty,Type::Data(n,_) if n=="IO") {
            return Err(ExecutionError::Static(
                "execution requires Prelude IO[A]".into(),
            ));
        }
        let mut action = self.start();
        loop {
            let Tag(tag, fields) = action else {
                unreachable!("checked IO value")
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
                    self.machine(vec![Task::Apply(1)], vec![k.clone(), option])
                }
                ("Write", [Tag(channel, _), Text(s), k]) => {
                    let dest = if *channel == "Stdout" {
                        &mut *out
                    } else {
                        &mut *err
                    };
                    writeln!(dest, "{s}")?;
                    dest.flush()?;
                    self.machine(vec![Task::Apply(0)], vec![k.clone()])
                }
                _ => unreachable!("checked Prelude action"),
            };
        }
    }
}
