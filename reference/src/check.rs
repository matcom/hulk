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

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Line => f.write_str("Option<String>"),
            _ => write!(f, "{self:?}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Capability {
    Equality,
    Ordering,
    Printing,
}

impl Type {
    fn supports(self, capability: Capability) -> bool {
        use Capability::*;
        match self {
            Self::Number | Self::String => matches!(capability, Equality | Ordering | Printing),
            Self::Boolean | Self::Unit => matches!(capability, Equality | Printing),
            Self::Line => capability == Equality,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OperandError {
    pub expected: Expected,
    pub actual: Vec<Operand>,
}

#[derive(Debug, Serialize)]
pub struct Expected {
    pub types: Vec<Type>,
    pub same_type: bool,
}

#[derive(Debug, Serialize)]
pub struct Operand {
    #[serde(rename = "type")]
    pub ty: Type,
    pub span: Span,
}

impl Expected {
    fn exact(ty: Type, count: usize) -> Self {
        Self {
            types: vec![ty],
            same_type: count > 1,
        }
    }

    fn for_capability(capability: Capability) -> Self {
        use Type::*;
        Self {
            types: [Number, String, Boolean, Unit, Line]
                .into_iter()
                .filter(|ty| ty.supports(capability))
                .collect(),
            same_type: capability != Capability::Printing,
        }
    }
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
    let invalid = |description: &str, expected: Expected| {
        let found = children
            .iter()
            .map(|e| e.ty.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let mut diagnostic = site.error(
            "check",
            "operand_type",
            format!("{text} requires {description}, found {found}"),
        );
        diagnostic.operands = Some(Box::new(OperandError {
            expected,
            actual: children
                .iter()
                .map(|e| Operand {
                    ty: e.ty,
                    span: e.span,
                })
                .collect(),
        }));
        diagnostic
    };
    let args = children.as_slice();
    let arity = |count: usize| {
        site.error(
            "check",
            "arity",
            format!("{text} expects {count} argument(s)"),
        )
    };
    let unary = || match args {
        [child] => Ok(child),
        _ => Err(arity(1)),
    };
    let printable = || {
        let child = unary()?;
        if !child.ty.supports(Capability::Printing) {
            return Err(invalid(
                "a printable value",
                Expected::for_capability(Capability::Printing),
            ));
        }
        Ok(child)
    };
    let (ty, op) = match text {
        "(" if children.is_empty() => (Unit, Op::Unit),
        "(" => (unary()?.ty, Op::Group),
        "{" => (children.last().map_or(Unit, |e| e.ty), Op::Block),
        "true" | "false" => (
            Boolean,
            Op::Boolean {
                value: text == "true",
            },
        ),
        "!" => {
            if unary()?.ty != Line {
                return Err(invalid("Option<String>", Expected::exact(Line, 1)));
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
                return Err(invalid(
                    "Number operands",
                    Expected::exact(Number, args.len()),
                ));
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
            if children
                .iter()
                .any(|e| !e.ty.supports(Capability::Printing))
            {
                return Err(invalid(
                    "printable operands",
                    Expected::for_capability(Capability::Printing),
                ));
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
            let [left, right] = args else {
                return Err(arity(2));
            };
            let (capability, description) = if matches!(text, "==" | "!=") {
                (Capability::Equality, "equatable operands of the same type")
            } else {
                (Capability::Ordering, "two Numbers or two Strings")
            };
            if left.ty != right.ty || !left.ty.supports(capability) {
                return Err(invalid(description, Expected::for_capability(capability)));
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
                let (ty, builtin) = match *name {
                    "readLine" => {
                        if !args.is_empty() {
                            return Err(arity(0));
                        }
                        (Line, Builtin::ReadLine)
                    }
                    "print" => {
                        printable()?;
                        (Unit, Builtin::Print)
                    }
                    "debug" => {
                        let child = printable()?;
                        (
                            child.ty,
                            Builtin::Debug {
                                expression: spelling(tokens, child.span),
                            },
                        )
                    }
                    _ => {
                        return Err(site.error(
                            "check",
                            "unknown_function",
                            format!("unknown function {name}"),
                        ));
                    }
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
