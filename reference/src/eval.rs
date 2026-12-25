use crate::{
    Diagnostic, Program,
    check::{Builtin, Expr, Function, Op},
};
use hulk_number::{Number, Range, RangeError};
use std::{
    borrow::Cow,
    fmt,
    io::{BufRead, Write},
    sync::Arc,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Range(Arc<Range>),
    Number(Arc<Number>),
    Text(Arc<String>),
    Boolean(bool),
    Unit,
    Line(Option<Arc<String>>),
}

impl Value {
    // Borrow text operands so concatenation only allocates the result buffer.
    fn printed(&self) -> Cow<'_, str> {
        match self {
            Self::Text(s) => Cow::Borrowed(s.as_str()),
            _ => Cow::Owned(self.to_string()),
        }
    }

    fn concat(&self, separator: &str, other: &Self) -> Self {
        let left = self.printed();
        let right = other.printed();
        let mut result = String::with_capacity(left.len() + separator.len() + right.len());
        result.push_str(&left);
        result.push_str(separator);
        result.push_str(&right);
        Self::Text(Arc::new(result))
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Range(r) => r.fmt(f),
            Self::Number(n) => n.fmt(f),
            Self::Text(s) => f.write_str(s),
            Self::Boolean(b) => b.fmt(f),
            Self::Unit => f.write_str("()"),
            Self::Line(line) => write!(f, "{line:?}"),
        }
    }
}

pub fn run(
    program: &Program,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<Value, Diagnostic> {
    Evaluator {
        input,
        out,
        err,
        locals: Vec::new(),
        functions: &program.functions,
        depth: 0,
    }
    .eval(&program.root)
}

struct Evaluator<'a> {
    locals: Vec<Option<Value>>,
    functions: &'a [Function],
    depth: usize,
    input: &'a mut dyn BufRead,
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
}

impl Expr {
    fn invalid_tree(&self) -> Diagnostic {
        self.site.error(
            "runtime",
            "invalid_tree",
            "inconsistent verified expression",
        )
    }
}

impl Evaluator<'_> {
    fn eval_loop(&mut self, e: &Expr) -> Result<Value, Diagnostic> {
        let [source, body] = e.children.as_slice() else {
            return Err(e.invalid_tree());
        };
        let mut last = Value::Unit;
        match &e.op {
            Op::While => loop {
                match self.eval(source)? {
                    Value::Boolean(false) => break,
                    Value::Boolean(true) => {}
                    _ => return Err(e.invalid_tree()),
                }
                drop(last);
                last = self.eval(body)?;
            },
            Op::For { slot, .. } => {
                let Value::Range(range) = self.eval(source)? else {
                    return Err(e.invalid_tree());
                };
                if *slot != self.locals.len() {
                    return Err(e.invalid_tree());
                }
                for n in range.iter() {
                    drop(last);
                    self.locals.push(Some(Value::Number(Arc::new(n))));
                    let result = self.eval(body);
                    self.locals.truncate(*slot);
                    last = result?;
                }
            }
            _ => return Err(e.invalid_tree()),
        }
        Ok(last)
    }

    fn number_arg(&mut self, child: &Expr) -> Result<Arc<Number>, Diagnostic> {
        match self.eval(child)? {
            Value::Number(n) => Ok(n),
            _ => Err(child.invalid_tree()),
        }
    }

    fn range(&mut self, e: &Expr) -> Result<Value, Diagnostic> {
        let [a, b, rest @ ..] = e.children.as_slice() else {
            return Err(e.invalid_tree());
        };
        let start = Arc::unwrap_or_clone(self.number_arg(a)?);
        let end = Arc::unwrap_or_clone(self.number_arg(b)?);
        let step = match rest {
            [] => None,
            [arg] => Some(Arc::unwrap_or_clone(self.number_arg(arg)?)),
            _ => return Err(e.invalid_tree()),
        };
        // Validate only after all argument effects have taken place.
        match Range::validate(start, end, step) {
            Ok(range) => Ok(Value::Range(Arc::new(range))),
            Err(error) => {
                let (arg, code) = match (error, rest) {
                    (RangeError::BadStart, _) => (a, "nonfinite_range"),
                    (RangeError::BadEnd, _) => (b, "nonfinite_range"),
                    (RangeError::BadStep, [arg]) => (arg, "nonfinite_range"),
                    (RangeError::ZeroStep, [arg]) => (arg, "zero_step"),
                    _ => return Err(e.invalid_tree()),
                };
                Err(arg.span.error("runtime", code, error.to_string()))
            }
        }
    }

    fn arithmetic(&mut self, e: &Expr) -> Result<Value, Diagnostic> {
        use Op::*;
        let [left, right] = e.children.as_slice() else {
            return Err(e.invalid_tree());
        };
        let a = self.number_arg(left)?;
        let b = self.number_arg(right)?;
        let result = match e.op {
            Add => a.plus(&b),
            Subtract => a.minus(&b),
            Multiply => a.times(&b),
            Divide => a.divide(&b),
            Remainder => a.remainder(&b),
            Power => a.power(&b),
            _ => return Err(e.invalid_tree()),
        }
        .map_err(|error| e.site.resource_limit(error))?;
        Ok(Value::Number(Arc::new(result)))
    }

    fn call(&mut self, e: &Expr, builtin: &Builtin) -> Result<Value, Diagnostic> {
        let io_error = |err: std::io::Error| e.site.error("runtime", "io", err.to_string());
        let invalid = || e.invalid_tree();
        match builtin {
            Builtin::Range => self.range(e),
            Builtin::Print => {
                let [child] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let value = self.eval(child)?;
                writeln!(self.out, "{value}")
                    .and_then(|_| self.out.flush())
                    .map_err(io_error)?;
                Ok(Value::Unit)
            }
            Builtin::Debug { expression } => {
                let [child] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let value = self.eval(child)?;
                let shown = match &value {
                    Value::Text(s) => format!(
                        "\"{}\"",
                        s.replace('\\', "\\\\")
                            .replace('"', "\\\"")
                            .replace('\n', "\\n")
                            .replace('\t', "\\t")
                    ),
                    _ => value.to_string(),
                };
                writeln!(self.err, "{expression} = {shown}")
                    .and_then(|_| self.err.flush())
                    .map_err(io_error)?;
                Ok(value)
            }
            Builtin::ReadLine => {
                let [] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let mut line = String::new();
                if self.input.read_line(&mut line).map_err(io_error)? == 0 {
                    return Ok(Value::Line(None));
                }
                // A final newline can double the capacity of an otherwise full buffer.
                line.shrink_to_fit();
                if line.ends_with('\n') {
                    line.pop();
                    if line.ends_with('\r') {
                        line.pop();
                    }
                }
                Ok(Value::Line(Some(Arc::new(line))))
            }
        }
    }

    fn eval_let(&mut self, e: &Expr) -> Result<Value, Diagnostic> {
        let invalid = || e.invalid_tree();
        let [bindings @ .., body] = e.children.as_slice() else {
            return Err(invalid());
        };
        let base = self.locals.len();
        for binding in bindings {
            let (Op::Bind { slot, replaces, .. }, [init]) =
                (&binding.op, binding.children.as_slice())
            else {
                return Err(invalid());
            };
            if *slot != self.locals.len() {
                return Err(invalid());
            }
            let value = self.eval(init)?;
            if let Some(old) = *replaces {
                // The initializer can still use the old slot. Retire it only now.
                if old < base || self.locals.get_mut(old).and_then(Option::take).is_none() {
                    return Err(invalid());
                }
            }
            self.locals.push(Some(value));
        }
        let result = self.eval(body);
        self.locals.truncate(base);
        result
    }

    fn invoke(&mut self, e: &Expr, index: usize) -> Result<Value, Diagnostic> {
        let function = self.functions.get(index).ok_or_else(|| e.invalid_tree())?;
        if function.parameters.len() != e.children.len() {
            return Err(e.invalid_tree());
        }
        let mut frame = Vec::with_capacity(e.children.len());
        for argument in &e.children {
            frame.push(Some(self.eval(argument)?));
        }
        let caller = std::mem::replace(&mut self.locals, frame);
        let result = self.eval(&function.body);
        self.locals = caller;
        result
    }

    fn eval(&mut self, e: &Expr) -> Result<Value, Diagnostic> {
        if self.depth >= 16384 {
            return Err(e
                .site
                .error("tool", "stack_limit", "evaluation stack limit exceeded"));
        }
        self.depth += 1;
        let result = stacker::maybe_grow(128 * 1024, 2 * 1024 * 1024, || self.evaluate(e));
        self.depth -= 1;
        result
    }

    fn evaluate(&mut self, e: &Expr) -> Result<Value, Diagnostic> {
        use Op::*;
        let invalid = || e.invalid_tree();
        match &e.op {
            While | For { .. } => self.eval_loop(e),
            Invoke { function, .. } => self.invoke(e, *function),
            Call { builtin } => self.call(e, builtin),
            Bind { .. } => Err(invalid()), // Only Let evaluates initializers.
            Let => self.eval_let(e),
            Variable { slot, .. } => {
                let [] = e.children.as_slice() else {
                    return Err(invalid());
                };
                self.locals
                    .get(*slot)
                    .and_then(Option::as_ref)
                    .cloned()
                    .ok_or_else(invalid)
            }
            Assign => {
                let [target, rhs] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let Variable {
                    slot,
                    mutable: true,
                    ..
                } = target.op
                else {
                    return Err(invalid());
                };
                let value = self.eval(rhs)?;
                *self
                    .locals
                    .get_mut(slot)
                    .and_then(Option::as_mut)
                    .ok_or_else(invalid)? = value.clone();
                Ok(value)
            }
            Not => {
                let [child] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let Value::Boolean(value) = self.eval(child)? else {
                    return Err(invalid());
                };
                Ok(Value::Boolean(!value))
            }
            And | Or => {
                let [left, right] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let Value::Boolean(value) = self.eval(left)? else {
                    return Err(invalid());
                };
                if value == matches!(e.op, Or) {
                    Ok(Value::Boolean(value))
                } else {
                    self.eval(right)
                }
            }
            Conditional => {
                let [branches @ .., fallback] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let (pairs, remainder) = branches.as_chunks::<2>();
                if pairs.is_empty() || !remainder.is_empty() {
                    return Err(invalid());
                }
                for [condition, body] in pairs {
                    let Value::Boolean(selected) = self.eval(condition)? else {
                        return Err(invalid());
                    };
                    if selected {
                        return self.eval(body);
                    }
                }
                self.eval(fallback)
            }
            Number { value } => {
                let [] = e.children.as_slice() else {
                    return Err(invalid());
                };
                Ok(Value::Number(Arc::new(value.clone())))
            }
            Text { value } => {
                let [] = e.children.as_slice() else {
                    return Err(invalid());
                };
                Ok(Value::Text(Arc::new(value.clone())))
            }
            Unit => {
                let [] = e.children.as_slice() else {
                    return Err(invalid());
                };
                Ok(Value::Unit)
            }
            Group => {
                let [child] = e.children.as_slice() else {
                    return Err(invalid());
                };
                self.eval(child)
            }
            Negate => {
                let [child] = e.children.as_slice() else {
                    return Err(invalid());
                };
                Ok(Value::Number(Arc::new(-Arc::unwrap_or_clone(
                    self.number_arg(child)?,
                ))))
            }
            Add | Subtract | Multiply | Divide | Remainder | Power => self.arithmetic(e),
            Boolean { value } => {
                let [] = e.children.as_slice() else {
                    return Err(invalid());
                };
                Ok(Value::Boolean(*value))
            }
            Block => {
                let Some((last, preceding)) = e.children.split_last() else {
                    return Ok(Value::Unit);
                };
                for child in preceding {
                    self.eval(child)?;
                }
                self.eval(last)
            }
            Concat | ConcatSpace => {
                let [left, right] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let left = self.eval(left)?;
                let right = self.eval(right)?;
                let separator = if matches!(e.op, ConcatSpace) { " " } else { "" };
                Ok(left.concat(separator, &right))
            }
            Equal | NotEqual => {
                let [left, right] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let equal = self.eval(left)? == self.eval(right)?;
                Ok(Value::Boolean(if matches!(e.op, Equal) {
                    equal
                } else {
                    !equal
                }))
            }
            Less | LessEqual | Greater | GreaterEqual => {
                let [left, right] = e.children.as_slice() else {
                    return Err(invalid());
                };
                let order = match (self.eval(left)?, self.eval(right)?) {
                    (Value::Number(a), Value::Number(b)) => a.partial_cmp(&b),
                    (Value::Text(a), Value::Text(b)) => Some(a.cmp(&b)),
                    _ => return Err(invalid()),
                };
                // NaN has no ordering, so all four comparisons are false.
                let Some(ord) = order else {
                    return Ok(Value::Boolean(false));
                };
                Ok(Value::Boolean(match e.op {
                    Less => ord.is_lt(),
                    LessEqual => ord.is_le(),
                    Greater => ord.is_gt(),
                    GreaterEqual => ord.is_ge(),
                    _ => return Err(invalid()),
                }))
            }
            Extract { expression } => {
                let [child] = e.children.as_slice() else {
                    return Err(invalid());
                };
                match self.eval(child)? {
                    Value::Line(Some(line)) => Ok(Value::Text(line)),
                    Value::Line(None) => Err(e.site.error(
                        "runtime",
                        "empty_option",
                        format!("{expression} cannot extract a value from None"),
                    )),
                    _ => Err(invalid()),
                }
            }
        }
    }
}
