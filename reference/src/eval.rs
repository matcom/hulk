use crate::{
    Diagnostic, Program,
    check::{Builtin, Expr, Op},
};
use std::{
    fmt,
    io::{BufRead, Write},
};

#[derive(Debug, PartialEq, PartialOrd)]
pub enum Value {
    Number(f64),
    Text(String),
    Boolean(bool),
    Unit,
    Line(Option<String>),
}

fn number(n: f64) -> String {
    if !n.is_finite() {
        return if n.is_nan() {
            "NaN"
        } else if n < 0.0 {
            "-Infinity"
        } else {
            "Infinity"
        }
        .into();
    }
    let mut buffer = ryu::Buffer::new();
    let raw = buffer.format_finite(n);
    let Some((mantissa, exp)) = raw.split_once('e') else {
        return raw.strip_suffix(".0").unwrap_or(raw).into();
    };
    let exp: i32 = exp.parse().unwrap();
    if !(-6..=20).contains(&exp) {
        return raw.into();
    }
    let sign = if n < 0.0 { "-" } else { "" };
    let digits = mantissa.trim_start_matches('-').replace('.', "");
    if exp < 0 {
        return format!("{sign}0.{}{digits}", "0".repeat((-exp - 1) as usize));
    }
    let point = exp as usize + 1;
    if point >= digits.len() {
        format!("{sign}{digits}{}", "0".repeat(point - digits.len()))
    } else {
        format!("{sign}{}.{}", &digits[..point], &digits[point..])
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => f.write_str(&number(*n)),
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
    Streams { input, out, err }.eval(&program.root)
}

struct Streams<'a> {
    input: &'a mut dyn BufRead,
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
}

impl Streams<'_> {
    fn eval(&mut self, e: &Expr) -> Result<Value, Diagnostic> {
        use Op::*;
        let io_error = |err: std::io::Error| e.site.error("runtime", "io", err.to_string());
        let children = &e.children;
        match &e.op {
            Number { value } => Ok(Value::Number(*value)),
            Text { value } => Ok(Value::Text(value.clone())),
            Unit => Ok(Value::Unit),
            Group => self.eval(&children[0]),
            Call {
                builtin: Builtin::Print,
            } => {
                let value = self.eval(&children[0])?;
                writeln!(self.out, "{value}")
                    .and_then(|_| self.out.flush())
                    .map_err(io_error)?;
                Ok(Value::Unit)
            }
            Negate => {
                let Value::Number(n) = self.eval(&children[0])? else {
                    unreachable!()
                };
                Ok(Value::Number(-n))
            }
            Add | Subtract | Multiply | Divide | Remainder | Power => {
                let Value::Number(a) = self.eval(&children[0])? else {
                    unreachable!()
                };
                let Value::Number(b) = self.eval(&children[1])? else {
                    unreachable!()
                };
                Ok(Value::Number(match e.op {
                    Add => a + b,
                    Subtract => a - b,
                    Multiply => a * b,
                    Divide => a / b,
                    Remainder => a % b,
                    Power => a.powf(b),
                    _ => unreachable!(),
                }))
            }
            Boolean { value } => Ok(Value::Boolean(*value)),
            Block => {
                let mut last = Value::Unit;
                for child in children {
                    last = self.eval(child)?;
                }
                Ok(last)
            }
            Concat | ConcatSpace => {
                let left = self.eval(&children[0])?;
                let right = self.eval(&children[1])?;
                let separator = if matches!(e.op, ConcatSpace) { " " } else { "" };
                Ok(Value::Text(format!("{left}{separator}{right}")))
            }
            Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual => {
                let left = self.eval(&children[0])?;
                let right = self.eval(&children[1])?;
                Ok(Value::Boolean(match e.op {
                    Equal => left == right,
                    NotEqual => left != right,
                    Less => left < right,
                    LessEqual => left <= right,
                    Greater => left > right,
                    GreaterEqual => left >= right,
                    _ => unreachable!(),
                }))
            }
            Call {
                builtin: Builtin::Debug { expression },
            } => {
                let value = self.eval(&children[0])?;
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
            Call {
                builtin: Builtin::ReadLine,
            } => {
                let mut line = String::new();
                if self.input.read_line(&mut line).map_err(io_error)? == 0 {
                    return Ok(Value::Line(None));
                }
                if line.ends_with('\n') {
                    line.pop();
                    if line.ends_with('\r') {
                        line.pop();
                    }
                }
                Ok(Value::Line(Some(line)))
            }
            Extract { expression } => {
                let Value::Line(line) = self.eval(&children[0])? else {
                    unreachable!()
                };
                line.map(Value::Text).ok_or_else(|| {
                    e.site.error(
                        "runtime",
                        "empty_option",
                        format!("{expression} cannot extract a value from None"),
                    )
                })
            }
        }
    }
}
