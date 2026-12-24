use crate::{
    Error, Result,
    lex::Literal as LiteralValue,
    parse::{Node, Syntax, Tree},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy)]
pub enum Builtin {
    #[serde(rename = "Prelude.print")]
    Print,
    #[serde(rename = "Prelude.debug")]
    Debug,
    #[serde(rename = "Prelude.readLine")]
    ReadLine,
}

pub type Resolved = Tree<Syntax<Builtin>>;
pub fn resolve(tree: Tree<Syntax>) -> Result<Resolved> {
    use Syntax::*;
    let mut nodes = vec![];
    for node in tree.nodes {
        let symbol = |s: &str| match s {
            "print" => Ok(Builtin::Print),
            "debug" => Ok(Builtin::Debug),
            "readLine" => Ok(Builtin::ReadLine),
            _ => Err(Error {
                phase: "resolve",
                offset: node.site[0],
                code: "unknown_name",
            }),
        };
        let kind = match node.kind.clone() {
            Literal(x) => Literal(x),
            Block => Block,
            Neg => Neg,
            Extract(s) => Extract(s),
            Binary(s) => Binary(s),
            Name(n) => Name(symbol(&n)?),
            Call { name, label } => Call {
                name: symbol(&name)?,
                label,
            },
        };
        nodes.push(node.map(kind));
    }
    Ok(Tree { nodes })
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Ty {
    Number,
    #[serde(rename = "String")]
    Text,
    Boolean,
    Unit,
    #[serde(rename = "Option[String]")]
    Line,
}

#[derive(Serialize, Deserialize)]
pub struct Typed {
    pub ty: Ty,
    pub operation: Operation,
}

#[derive(Serialize, Deserialize)]
pub enum Operation {
    Number(#[serde(with = "hulk_core::binary64")] f64),
    Text(String),
    Boolean(bool),
    Block,
    ReadLine,
    Print,
    Debug(String),
    Extract(String),
    Neg,
    Arithmetic(Arithmetic),
    Concat { space: bool },
    Compare { operator: Comparison, operand: Ty },
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub enum Comparison {
    #[serde(rename = "==")]
    Eq,
    #[serde(rename = "!=")]
    Ne,
    #[serde(rename = "<")]
    Lt,
    #[serde(rename = "<=")]
    Le,
    #[serde(rename = ">")]
    Gt,
    #[serde(rename = ">=")]
    Ge,
}
impl TryFrom<String> for Comparison {
    type Error = &'static str;
    fn try_from(op: String) -> std::result::Result<Self, Self::Error> {
        match op.as_str() {
            "==" => Ok(Self::Eq),
            "!=" => Ok(Self::Ne),
            "<" => Ok(Self::Lt),
            "<=" => Ok(Self::Le),
            ">" => Ok(Self::Gt),
            ">=" => Ok(Self::Ge),
            _ => Err("unknown comparison"),
        }
    }
}

impl Comparison {
    pub fn accepts(self, t: Ty) -> bool {
        matches!(self, Self::Eq | Self::Ne) || matches!(t, Ty::Number | Ty::Text)
    }
}

// Child indices have already been checked by the document reader.
pub fn valid_types(tree: &Tree<Typed>) -> bool {
    use Operation as Op;
    use Ty::*;
    tree.nodes.iter().all(|node| {
        let args: Vec<_> = node
            .children
            .iter()
            .map(|&i| tree.nodes[i].kind.ty)
            .collect();
        let ty = match (&node.kind.operation, args.as_slice()) {
            (Op::Number(_), []) | (Op::Neg, [Number]) | (Op::Arithmetic(_), [Number, Number]) => {
                Number
            }
            (Op::Text(_), []) | (Op::Extract(_), [Line]) => Text,
            (Op::Boolean(_), []) => Boolean,
            (Op::Block, _) => args.last().copied().unwrap_or(Unit),
            (Op::ReadLine, []) => Line,
            (Op::Print, [t]) if *t != Line => Unit,
            (Op::Debug(_), [t]) if *t != Line => *t,
            (Op::Concat { .. }, [a, b]) if *a != Line && *b != Line => Text,
            (Op::Compare { operator, operand }, [a, b])
                if a == operand && b == operand && operator.accepts(*operand) =>
            {
                Boolean
            }
            _ => return false,
        };
        ty == node.kind.ty
    })
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Arithmetic {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
}
impl Arithmetic {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
            Self::Div => "div",
            Self::Rem => "rem",
            Self::Pow => "pow",
        }
    }
}

pub fn typecheck(tree: Resolved) -> Result<Tree<Typed>> {
    use Operation as Op;
    use Syntax::*;
    use Ty::*;
    let mut nodes: Vec<Node<Typed>> = vec![];
    for node in tree.nodes {
        let args: Vec<_> = node.children.iter().map(|&i| nodes[i].kind.ty).collect();
        let at = node.site[0];
        let bad = Error::check(at, "operand_type");
        let printable = |t: Ty| {
            if t == Line {
                Err(Error::check(at, "not_printable"))
            } else {
                Ok(())
            }
        };
        let (ty, operation) = match (&node.kind, args.as_slice()) {
            (Literal(LiteralValue::Number { digits }), []) => (
                Number,
                Op::Number(
                    digits
                        .parse()
                        .map_err(|_| Error::check(at, "invalid_number"))?,
                ),
            ),
            (Literal(LiteralValue::Text(s)), []) => (Text, Op::Text(s.clone())),
            (Literal(LiteralValue::Boolean(b)), []) => (Boolean, Op::Boolean(*b)),
            (Block, _) => (args.last().copied().unwrap_or(Unit), Op::Block),
            (
                Call {
                    name: Builtin::ReadLine,
                    ..
                },
                [],
            ) => (Line, Op::ReadLine),
            (
                Call {
                    name: Builtin::Print,
                    ..
                },
                [t],
            ) => {
                printable(*t)?;
                (Unit, Op::Print)
            }
            (
                Call {
                    name: Builtin::Debug,
                    label,
                },
                [t],
            ) => {
                printable(*t)?;
                (*t, Op::Debug(label.clone()))
            }
            (Call { .. }, _) => return Err(Error::check(at, "expected_token")),
            (Name(_), _) => return Err(Error::check(at, "expected_call")),
            (Neg, [Number]) => (Number, Op::Neg),
            (Extract(s), [Line]) => (Text, Op::Extract(s.clone())),
            (Binary(op), [a, b]) => match op.as_str() {
                "@" | "@@" => {
                    printable(*a)?;
                    printable(*b)?;
                    (Text, Op::Concat { space: op == "@@" })
                }
                _ if a != b => return Err(bad),
                "==" | "!=" | "<" | "<=" | ">" | ">=" => {
                    let operator = Comparison::try_from(op.clone()).map_err(|_| bad)?;
                    if !operator.accepts(*a) {
                        return Err(bad);
                    }
                    (
                        Boolean,
                        Op::Compare {
                            operator,
                            operand: *a,
                        },
                    )
                }
                _ if *a == Number => {
                    let f = match op.as_str() {
                        "+" => Arithmetic::Add,
                        "-" => Arithmetic::Sub,
                        "*" => Arithmetic::Mul,
                        "/" => Arithmetic::Div,
                        "%" => Arithmetic::Rem,
                        "^" => Arithmetic::Pow,
                        _ => return Err(bad),
                    };
                    (Number, Op::Arithmetic(f))
                }
                _ => return Err(bad),
            },
            _ => return Err(bad),
        };
        nodes.push(node.map(Typed { ty, operation }));
    }
    Ok(Tree { nodes })
}
