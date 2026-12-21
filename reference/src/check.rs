use crate::{
    Diagnostic, Span,
    lexer::{Kind, Token},
    parser::Syntax,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Program {
    source: String,
    pub(crate) root: Expr,
}

impl Program {
    pub fn result_type(&self) -> Type {
        self.root.ty
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Type {
    Number,
    String,
    Boolean,
    Unit,
    #[serde(rename = "Option<String>")]
    Line,
}

#[derive(Debug, Serialize)]
pub(crate) struct Expr {
    pub span: Span,
    pub site: Span,
    #[serde(rename = "type")]
    pub ty: Type,
    #[serde(flatten)]
    pub op: Op,
    pub children: Vec<Expr>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Op {
    Number {
        #[serde(serialize_with = "serialize_number")]
        value: f64,
    },
    Text {
        value: String,
    },
    Boolean {
        value: bool,
    },
    Unit,
    Group,
    Block,
    Negate,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Power,
    Concat,
    ConcatSpace,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Call {
        builtin: Builtin,
    },
    Extract {
        expression: String,
    },
}

fn serialize_number<S: serde::Serializer>(n: &f64, s: S) -> Result<S::Ok, S::Error> {
    if n.is_infinite() {
        s.serialize_str("Infinity")
    } else {
        s.serialize_f64(*n)
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "name", rename_all = "camelCase")]
pub(crate) enum Builtin {
    Print,
    Debug { expression: String },
    ReadLine,
}

pub fn verify(source: &str, tokens: &[Token], syntax: Syntax) -> Result<Program, Diagnostic> {
    Ok(Program {
        source: source.into(),
        root: check(tokens, syntax)?,
    })
}

// Gaps between tokens contain only comments and whitespace.
fn spelling(tokens: &[Token], span: Span) -> String {
    let mut result = String::new();
    let mut end = span.start.offset;
    let first = tokens.partition_point(|t| t.span.start.offset < end);
    for token in &tokens[first..] {
        if token.span.start.offset >= span.end.offset {
            break;
        }
        if token.span.start.offset > end {
            result.push(' ');
        }
        result.push_str(token.text);
        end = token.span.end.offset;
    }
    result
}

fn check(tokens: &[Token], node: Syntax) -> Result<Expr, Diagnostic> {
    use Type::*;
    let site = node.token.span;
    let text = node.token.text;
    let children = node
        .children
        .into_iter()
        .map(|child| check(tokens, child))
        .collect::<Result<Vec<_>, _>>()?;
    let invalid = |expected: &str| {
        let found = children
            .iter()
            .map(|e| format!("{:?}", e.ty))
            .collect::<Vec<_>>()
            .join(", ");
        site.error(
            "check",
            "operand_type",
            format!("{text} requires {expected}, found {found}"),
        )
    };
    let (ty, op) = match text {
        "(" if children.is_empty() => (Unit, Op::Unit),
        "(" => (children[0].ty, Op::Group),
        "{" => (children.last().map_or(Unit, |e| e.ty), Op::Block),
        "true" | "false" => (
            Boolean,
            Op::Boolean {
                value: text == "true",
            },
        ),
        "!" => {
            if children[0].ty != Line {
                return Err(invalid("Option<String>"));
            }
            (
                String,
                Op::Extract {
                    expression: spelling(tokens, node.span),
                },
            )
        }
        "+" | "-" | "*" | "/" | "%" | "^" => {
            if children.iter().any(|e| e.ty != Number) {
                return Err(invalid("Number operands"));
            }
            let op = match text {
                "+" => Op::Add,
                "-" if children.len() == 1 => Op::Negate,
                "-" => Op::Subtract,
                "*" => Op::Multiply,
                "/" => Op::Divide,
                "%" => Op::Remainder,
                _ => Op::Power,
            };
            (Number, op)
        }
        "@" | "@@" => {
            if children.iter().any(|e| e.ty == Line) {
                return Err(invalid("printable operands"));
            }
            (
                String,
                if text == "@" {
                    Op::Concat
                } else {
                    Op::ConcatSpace
                },
            )
        }
        "==" | "!=" | "<" | "<=" | ">" | ">=" => {
            let ty = children[0].ty;
            let equality = matches!(text, "==" | "!=");
            if ty != children[1].ty || ty == Line || (!equality && !matches!(ty, Number | String)) {
                return Err(invalid("comparable operands of the same type"));
            }
            (
                Boolean,
                match text {
                    "==" => Op::Equal,
                    "!=" => Op::NotEqual,
                    "<" => Op::Less,
                    "<=" => Op::LessEqual,
                    ">" => Op::Greater,
                    _ => Op::GreaterEqual,
                },
            )
        }
        _ => match &node.token.kind {
            Kind::Number(n) => (Number, Op::Number { value: *n }),
            Kind::Text(s) => (String, Op::Text { value: s.clone() }),
            Kind::Name(name) => {
                let arity = match *name {
                    "print" | "debug" => 1,
                    "readLine" => 0,
                    _ => {
                        return Err(site.error(
                            "check",
                            "unknown_function",
                            format!("unknown function {name}"),
                        ));
                    }
                };
                if children.len() != arity {
                    return Err(site.error(
                        "check",
                        "arity",
                        format!("{name} expects {arity} argument(s)"),
                    ));
                }
                let (ty, builtin) = match *name {
                    "readLine" => (Line, Builtin::ReadLine),
                    _ if children[0].ty == Line => return Err(invalid("a printable value")),
                    "print" => (Unit, Builtin::Print),
                    _ => (
                        children[0].ty,
                        Builtin::Debug {
                            expression: spelling(tokens, children[0].span),
                        },
                    ),
                };
                (ty, Op::Call { builtin })
            }
            _ => unreachable!("parser only constructs expressions"),
        },
    };
    Ok(Expr {
        span: node.span,
        site,
        ty,
        op,
        children,
    })
}
