use crate::{
    Error, Result,
    lex::Literal as LiteralValue,
    parse::{Annotation, Node, Syntax, Tree},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy)]
pub enum Symbol {
    Local(usize),
    #[serde(rename = "Prelude.print")]
    Print,
    #[serde(rename = "Prelude.debug")]
    Debug,
    #[serde(rename = "Prelude.readLine")]
    ReadLine,
    #[serde(rename = "Prelude.range")]
    Range,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Declaration {
    pub id: usize,
    pub name: String,
    pub mutable: bool,
}

pub type Resolved = Tree<Syntax<Symbol, Declaration>>;
pub fn resolve(tree: Tree<Syntax>) -> Result<Resolved> {
    use Syntax::*;
    let mut nodes = vec![];
    let mut locals: Vec<Declaration> = vec![];
    let mut next_id = 0;
    for node in tree.nodes {
        let symbol = |s: &str| match s {
            "print" => Ok(Symbol::Print),
            "debug" => Ok(Symbol::Debug),
            "readLine" => Ok(Symbol::ReadLine),
            "range" => Ok(Symbol::Range),
            _ => Err(Error {
                phase: "resolve",
                offset: node.site[0],
                end: None,
                code: "unknown_name",
            }),
        };
        let kind = match node.kind.clone() {
            // Postorder visits the initializer before Bind and the body before Let.
            Bind {
                declaration: binding,
                annotation,
            } => {
                let declaration = Declaration {
                    id: next_id,
                    name: binding.name,
                    mutable: binding.mutable,
                };
                next_id += 1;
                locals.push(declaration.clone());
                Bind {
                    declaration,
                    annotation,
                }
            }
            Iter(binding) => {
                let declaration = Declaration {
                    id: next_id,
                    name: binding.name,
                    mutable: false,
                };
                next_id += 1;
                locals.push(declaration.clone());
                Iter(declaration)
            }
            For => {
                locals.pop();
                For
            }
            Let => {
                locals.truncate(locals.len() - (node.children.len() - 1));
                Let
            }
            Literal(x) => Literal(x),
            Block => Block,
            Conditional => Conditional,
            While => While,
            Not => Not,
            Neg => Neg,
            Extract(s) => Extract(s),
            Binary(s) => Binary(s),
            Name(n) => Name(match locals.iter().rev().find(|d| d.name == n) {
                Some(d) => Symbol::Local(d.id),
                None => symbol(&n)?,
            }),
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
#[serde(try_from = "String", into = "String")]
pub enum Ty {
    Number,
    Text,
    Boolean,
    Unit,
    Line,
    Range,
    Union(u8),
}

impl Ty {
    // One bit per source type. The table also fixes the order on the wire.
    const MEMBERS: [(Self, &str); 6] = [
        (Self::Number, "Number"),
        (Self::Text, "String"),
        (Self::Boolean, "Boolean"),
        (Self::Unit, "Unit"),
        (Self::Line, "Option[String]"),
        (Self::Range, "Range"),
    ];

    fn mask(self) -> u8 {
        match self {
            Self::Number => 1,
            Self::Text => 1 << 1,
            Self::Boolean => 1 << 2,
            Self::Unit => 1 << 3,
            Self::Line => 1 << 4,
            Self::Range => 1 << 5,
            Self::Union(bits) => bits,
        }
    }

    fn join(self, other: Self) -> Self {
        if self == other {
            self
        } else {
            Self::Union(self.mask() | other.mask())
        }
    }

    pub fn members(self) -> impl Iterator<Item = Self> {
        let mask = self.mask();
        Self::MEMBERS
            .into_iter()
            .filter_map(move |(ty, _)| (mask & ty.mask() != 0).then_some(ty))
    }

    fn printable(self) -> bool {
        self.members().all(|t| t != Self::Line)
    }
}

impl From<Ty> for String {
    fn from(ty: Ty) -> Self {
        let mask = ty.mask();
        Ty::MEMBERS
            .iter()
            .filter_map(|&(member, name)| (mask & member.mask() != 0).then_some(name))
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

impl TryFrom<String> for Ty {
    type Error = &'static str;
    fn try_from(s: String) -> std::result::Result<Self, Self::Error> {
        let mut ty: Option<Self> = None;
        for name in s.split(" | ") {
            let &(member, _) = Self::MEMBERS
                .iter()
                .find(|(_, n)| *n == name)
                .ok_or("unknown type")?;
            ty = Some(ty.map_or(member, |t| t.join(member)));
        }
        ty.filter(|&t| String::from(t) == s)
            .ok_or("noncanonical type")
    }
}

#[derive(Serialize, Deserialize)]
pub struct Typed {
    pub ty: Ty,
    pub operation: Operation,
}

#[derive(Serialize, Deserialize)]
pub enum Operation {
    Let,
    Bind {
        declaration: Declaration,
        annotation: Option<Annotation>,
    },
    Local(usize),
    Assign(usize),
    Number(hulk_number::Number),
    Text(String),
    Boolean(bool),
    Block,
    ReadLine,
    Print,
    Debug(String),
    Extract(String),
    Conditional,
    While,
    Iter(Declaration),
    For,
    Range,
    Not,
    And,
    Or,
    Neg,
    Arithmetic(Arithmetic),
    Concat {
        space: bool,
    },
    Compare {
        operator: Comparison,
        operand: Ty,
    },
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
    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Eq => "==",
            Self::Ne => "!=",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
        }
    }

    pub fn accepts(self, t: Ty) -> bool {
        !matches!(t, Ty::Union(_) | Ty::Range)
            && (matches!(self, Self::Eq | Self::Ne) || matches!(t, Ty::Number | Ty::Text))
    }
}

fn annotated(hint: &Annotation) -> Result<Ty> {
    match hint.name.as_str() {
        "Number" => Ok(Ty::Number),
        "String" => Ok(Ty::Text),
        "Boolean" => Ok(Ty::Boolean),
        "Unit" => Ok(Ty::Unit),
        "Range" => Ok(Ty::Range),
        _ => Err(Error::check(hint.span[0], "unknown_type")),
    }
}

// Parentheses widen the expression span but leave the name site unchanged.
fn assignment_target(node: &Node<Typed>) -> Option<usize> {
    match node.kind.operation {
        Operation::Local(id) if node.span == node.site => Some(id),
        _ => None,
    }
}

// Child indices have already been checked by the document reader.
pub fn valid_types(tree: &Tree<Typed>) -> bool {
    use Operation as Op;
    use Ty::*;
    let mut types = vec![];
    let mut writable = vec![];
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
            (Op::Boolean(_), [])
            | (Op::Not, [Boolean])
            | (Op::And | Op::Or, [Boolean, Boolean]) => Boolean,
            (Op::Range, [Number, Number] | [Number, Number, Number]) => Range,
            (Op::Iter(_), [Range]) => {
                types.push(Number);
                writable.push(false);
                Range
            }
            (Op::For, [Range, body]) => body.join(Unit),
            (Op::While, [Boolean, body]) => body.join(Unit),
            (Op::Conditional, [Boolean, yes, no]) => yes.join(*no),
            (Op::Local(id), []) => match types.get(*id) {
                Some(t) => *t,
                None => return false,
            },
            (
                Op::Bind {
                    annotation,
                    declaration,
                },
                [t],
            ) => {
                if annotation
                    .as_ref()
                    .is_some_and(|a| annotated(a).ok() != Some(*t))
                {
                    return false;
                }
                writable.push(declaration.mutable);
                types.push(*t);
                *t
            }
            (Op::Assign(destination), [target, value]) => {
                let Some(id) = assignment_target(&tree.nodes[node.children[0]]) else {
                    return false;
                };
                if *destination != id
                    || writable.get(id) != Some(&true)
                    || target.join(*value) != *target
                {
                    return false;
                }
                *target
            }
            (Op::Let, [.., body]) => *body,
            (Op::Block, _) => args.last().copied().unwrap_or(Unit),
            (Op::ReadLine, []) => Line,
            (Op::Print, [t]) if t.printable() => Unit,
            (Op::Debug(_), [t]) if t.printable() => *t,
            (Op::Concat { .. }, [a, b]) if a.printable() && b.printable() => Text,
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
    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Rem => "%",
            Self::Pow => "^",
        }
    }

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
    let mut types = vec![];
    let mut writable = vec![];
    let mut nodes: Vec<Node<Typed>> = vec![];
    for node in tree.nodes {
        let args: Vec<_> = node.children.iter().map(|&i| nodes[i].kind.ty).collect();
        let at = node.site[0];
        let bad = Error::check(at, "operand_type");
        let printable = |t: Ty| {
            if !t.printable() {
                Err(Error::check(at, "not_printable"))
            } else {
                Ok(())
            }
        };
        let (ty, operation) = match (&node.kind, args.as_slice()) {
            (Literal(LiteralValue::Number { digits }), []) => (
                Number,
                Op::Number(digits.parse().map_err(|e| match e {
                    hulk_number::Error::ResourceLimit => Error::resource_limit(at),
                    hulk_number::Error::InvalidNumeral => Error::check(at, "invalid_number"),
                })?),
            ),
            (Literal(LiteralValue::Text(s)), []) => (Text, Op::Text(s.clone())),
            (Literal(LiteralValue::Boolean(b)), []) => (Boolean, Op::Boolean(*b)),
            (
                Bind {
                    declaration,
                    annotation,
                },
                [init],
            ) => {
                if let Some(hint) = annotation
                    && annotated(hint)? != *init
                {
                    return Err(bad);
                }
                writable.push(declaration.mutable);
                types.push(*init);
                (
                    *init,
                    Op::Bind {
                        declaration: declaration.clone(),
                        annotation: annotation.clone(),
                    },
                )
            }
            (Let, [.., body]) => (*body, Op::Let),
            (Name(Symbol::Local(id)), []) => (types[*id], Op::Local(*id)),
            (Block, _) => (args.last().copied().unwrap_or(Unit), Op::Block),
            (
                Call {
                    name: Symbol::ReadLine,
                    ..
                },
                [],
            ) => (Line, Op::ReadLine),
            (
                Call {
                    name: Symbol::Print,
                    ..
                },
                [t],
            ) => {
                printable(*t)?;
                (Unit, Op::Print)
            }
            (
                Call {
                    name: Symbol::Debug,
                    label,
                },
                [t],
            ) => {
                printable(*t)?;
                (*t, Op::Debug(label.clone()))
            }
            (
                Call {
                    name: Symbol::Range,
                    ..
                },
                operands,
            ) => {
                if !matches!(operands.len(), 2 | 3) {
                    return Err(Error::check(at, "arity"));
                }
                if operands.iter().any(|t| *t != Number) {
                    return Err(bad);
                }
                (Range, Op::Range)
            }
            (Call { .. }, _) => return Err(Error::check(at, "expected_token")),
            (Name(_), _) => return Err(Error::check(at, "expected_call")),
            (Iter(decl), [Range]) => {
                types.push(Number);
                writable.push(false);
                (Range, Op::Iter(decl.clone()))
            }
            (For, [Range, body]) => (body.join(Unit), Op::For),
            (While, [Boolean, body]) => (body.join(Unit), Op::While),
            (Conditional, [Boolean, yes, no]) => (yes.join(*no), Op::Conditional),
            (Conditional | While | Iter(_), [_, ..]) => {
                let [start, end] = nodes[node.children[0]].span;
                return Err(Error {
                    end: Some(end),
                    ..Error::check(start, "operand_type")
                });
            }
            (Not, [Boolean]) => (Boolean, Op::Not),
            (Neg, [Number]) => (Number, Op::Neg),
            (Extract(s), [Line]) => (Text, Op::Extract(s.clone())),
            (Binary(op), [a, b]) => match op.as_str() {
                ":=" => {
                    let target = &nodes[node.children[0]];
                    let [start, end] = target.span;
                    let invalid = |code| Error {
                        end: Some(end),
                        ..Error::check(start, code)
                    };
                    let Some(id) = assignment_target(target) else {
                        return Err(invalid("invalid_target"));
                    };
                    if !writable[id] {
                        return Err(invalid("read_only"));
                    }
                    if a.join(*b) != *a {
                        return Err(bad);
                    }
                    (*a, Op::Assign(id))
                }
                "@" | "@@" => {
                    printable(*a)?;
                    printable(*b)?;
                    (Text, Op::Concat { space: op == "@@" })
                }
                _ if a != b => return Err(bad),
                "&" if *a == Boolean => (Boolean, Op::And),
                "|" if *a == Boolean => (Boolean, Op::Or),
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
