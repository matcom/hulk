//! Explicit HULK Core programs. See Programming HULK, appendices A and B.

use serde::{Deserialize, Serialize};
mod check;
mod eval;
mod prelude;
mod snapshot;
pub use snapshot::{Snapshot, Verified};

pub use eval::{ExecutionError, Value};
pub use prelude::{Constant, Native, show_number};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Type {
    Var(String),
    Data(String, Vec<Type>),
    Arrow(Vec<Type>, Box<Type>),
}

impl Type {
    pub fn named(name: &str) -> Self {
        Self::Data(name.into(), vec![])
    }

    pub fn arrow(inputs: Vec<Type>, result: Type) -> Self {
        Self::Arrow(inputs, Box::new(result))
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Data {
    pub name: String,
    pub params: Vec<String>,
    pub constructors: Vec<(String, Vec<Type>)>,
}

pub type Params = Vec<(String, Type)>;

pub struct Function {
    pub name: String,
    pub params: Vec<String>,
    pub inputs: Params,
    pub result: Type,
    pub body: Expr,
}

pub struct Arm(pub String, pub Vec<String>, pub Expr);

pub enum Expr {
    Ref(String, Vec<Type>),
    Lambda(Params, Type, Box<Expr>),
    Apply(Box<Expr>, Vec<Expr>),
    Construct(String, Vec<Type>, Vec<Expr>),
    Match(Box<Expr>, Vec<Arm>),
}

impl Expr {
    pub fn name(name: &str) -> Self {
        Self::Ref(name.into(), vec![])
    }

    pub fn call(self, args: Vec<Expr>) -> Self {
        Self::Apply(Box::new(self), args)
    }

    pub fn tag(name: &str, fields: Vec<Expr>) -> Self {
        Self::Construct(name.into(), vec![], fields)
    }
}

pub struct Program {
    pub data: Vec<Data>,
    pub functions: Vec<Function>,
    pub entry: Expr,
    prelude: Option<prelude::Prelude>,
}

impl Program {
    pub fn new(entry: Expr) -> Self {
        Self {
            data: vec![],
            functions: vec![],
            entry,
            prelude: None,
        }
    }
}

/// JSON numbers cannot distinguish all binary64 values.
pub mod binary64 {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    pub fn serialize<S: Serializer>(value: &f64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{:016x}", value.to_bits()))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
        let bits = String::deserialize(d)?;
        if bits.len() != 16 || !bits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(D::Error::custom("expected 16 hexadecimal digits"));
        }
        u64::from_str_radix(&bits, 16)
            .map(f64::from_bits)
            .map_err(D::Error::custom)
    }
}
