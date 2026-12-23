use crate::{Arm, Data, Expr, Function, Program, Type, Value};
use Expr::{Construct, Lambda, Match, Ref};
use Type::Var;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub enum Constant {
    Number(#[serde(with = "crate::binary64")] f64),
    Text(String),
}

impl Constant {
    pub fn ty(&self) -> Type {
        match self {
            Self::Number(_) => Type::named("Number"),
            Self::Text(_) => Type::named("String"),
        }
    }

    pub(crate) fn value(&self) -> Value<'_> {
        match self {
            Self::Number(x) => Value::Number(*x),
            Self::Text(s) => Value::Text(s.as_str().into()),
        }
    }
}

pub(crate) const OPAQUE: [&str; 2] = ["Number", "String"];

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Native {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Neg,
    Pow,
    EqNumber,
    LtNumber,
    LeNumber,
    EqString,
    LtString,
    LeString,
    ShowNumber,
    Quote,
    Concat,
}

use Native::*;
pub(crate) const NATIVES: [Native; 16] = [
    Add, Sub, Mul, Div, Rem, Neg, Pow, EqNumber, LtNumber, LeNumber, EqString, LtString, LeString,
    ShowNumber, Quote, Concat,
];

/// Shortest decimal with fixed notation for exponents -6 through 20.
pub fn show_number(x: f64) -> String {
    if x == 0.0 && x.is_sign_negative() {
        return "-0".into();
    }
    ryu_js::Buffer::new().format(x).replace("e+", "e")
}

fn quote(s: &str) -> String {
    let mut result = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                result.push('\\');
                result.push(c);
            }
            '\n' => result.push_str("\\n"),
            '\t' => result.push_str("\\t"),
            _ => result.push(c),
        }
    }
    result.push('"');
    result
}

impl Native {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Add => "add",
            Sub => "sub",
            Mul => "mul",
            Rem => "rem",
            Neg => "neg",
            LtNumber => "ltNumber",
            LeNumber => "leNumber",
            EqString => "eqString",
            LtString => "ltString",
            LeString => "leString",
            Quote => "quote",
            Div => "div",
            Pow => "pow",
            EqNumber => "eqNumber",
            ShowNumber => "showNumber",
            Concat => "concat",
        }
    }

    pub(crate) fn ty(self) -> Type {
        let n = Type::named("Number");
        let s = Type::named("String");
        match self {
            Neg => Type::arrow(vec![n.clone()], n),
            Quote => Type::arrow(vec![s.clone()], s),
            Add | Sub | Mul | Rem | Div | Pow => Type::arrow(vec![n.clone(), n.clone()], n),
            EqString | LtString | LeString => {
                Type::arrow(vec![s.clone(), s], Type::named("Boolean"))
            }
            EqNumber | LtNumber | LeNumber => {
                Type::arrow(vec![n.clone(), n], Type::named("Boolean"))
            }
            ShowNumber => Type::arrow(vec![n], s),
            Concat => Type::arrow(vec![s.clone(), s.clone()], s),
        }
    }

    pub(crate) fn apply<'a>(self, args: &[Value<'a>]) -> Result<Value<'a>, String> {
        use Value::{Number, Tag, Text};
        let boolean = |value| Tag(if value { "True" } else { "False" }, [].into());
        Ok(match (self, args) {
            (Neg, [Number(x)]) => Number(-x),
            (Sub, [Number(x), Number(y)]) => Number(x - y),
            (Mul, [Number(x), Number(y)]) => Number(x * y),
            (Rem, [Number(x), Number(y)]) => Number(x % y),
            (Add, [Number(x), Number(y)]) => Number(x + y),
            (Div, [Number(x), Number(y)]) => Number(x / y),
            (Pow, [Number(x), Number(y)]) => Number(libm::pow(*x, *y)),
            (EqNumber, [Number(x), Number(y)]) => boolean(x == y),
            (LtNumber, [Number(x), Number(y)]) => boolean(x < y),
            (LeNumber, [Number(x), Number(y)]) => boolean(x <= y),
            (EqString, [Text(x), Text(y)]) => boolean(x == y),
            (LtString, [Text(x), Text(y)]) => boolean(x < y),
            (LeString, [Text(x), Text(y)]) => boolean(x <= y),
            (ShowNumber, [Number(x)]) => Text(show_number(*x).into()),
            (Quote, [Text(s)]) => Text(quote(s).into()),
            (Concat, [Text(x), Text(y)]) => Text(format!("{x}{y}").into()),
            _ => return Err("invalid native arguments".into()),
        })
    }
}

pub(crate) struct Prelude {
    pub data: Vec<Data>,
    pub functions: Vec<Function>,
    pub constants: Vec<(String, Constant)>,
}

pub(crate) fn io(t: Type) -> Type {
    Type::Data("IO".into(), vec![t])
}

fn line() -> Type {
    Type::Data("Option".into(), vec![Type::named("String")])
}

impl Program {
    /// Link the fixed Prelude without exposing its declarations for mutation.
    pub fn with_prelude(entry: Expr, constants: Vec<(String, Constant)>) -> Self {
        let a = Var("A".into());
        let data = vec![
            Data {
                name: "Boolean".into(),
                params: vec![],
                constructors: vec![("False".into(), vec![]), ("True".into(), vec![])],
            },
            Data {
                name: "Unit".into(),
                params: vec![],
                constructors: vec![("MkUnit".into(), vec![])],
            },
            Data {
                name: "Option".into(),
                params: vec!["A".into()],
                constructors: vec![("None".into(), vec![]), ("Some".into(), vec![a.clone()])],
            },
            Data {
                name: "Channel".into(),
                params: vec![],
                constructors: vec![("Stdout".into(), vec![]), ("Stderr".into(), vec![])],
            },
            Data {
                name: "IO".into(),
                params: vec!["A".into()],
                constructors: vec![
                    ("Done".into(), vec![a.clone()]),
                    (
                        "Read".into(),
                        vec![Type::arrow(vec![line()], io(a.clone()))],
                    ),
                    (
                        "Write".into(),
                        vec![
                            Type::named("Channel"),
                            Type::named("String"),
                            Type::arrow(vec![], io(a.clone())),
                        ],
                    ),
                    ("Fail".into(), vec![Type::named("String")]),
                ],
            },
        ];
        let pure = Function {
            name: "pure".into(),
            params: vec!["A".into()],
            inputs: vec![("x".into(), a.clone())],
            result: io(a.clone()),
            body: Construct("Done".into(), vec![a], vec![Expr::name("x")]),
        };
        let mut program = Self::new(entry);
        program.prelude = Some(Prelude {
            data,
            functions: vec![pure, bind()],
            constants,
        });
        program
    }
}

// Build the Appendix B definition with explicit instantiations on recursive calls.
fn bind() -> Function {
    let a = Var("A".into());
    let b = Var("B".into());
    let resume = |args| {
        Ref("bind".into(), vec![a.clone(), b.clone()])
            .call(vec![Expr::name("k").call(args), Expr::name("f")])
    };
    let read = Lambda(
        vec![("line".into(), line())],
        io(b.clone()),
        Box::new(resume(vec![Expr::name("line")])),
    );
    let write = Lambda(vec![], io(b.clone()), Box::new(resume(vec![])));
    let request = |tag: &str, fields| Construct(tag.into(), vec![b.clone()], fields);
    Function {
        name: "bind".into(),
        params: vec!["A".into(), "B".into()],
        inputs: vec![
            ("m".into(), io(a.clone())),
            ("f".into(), Type::arrow(vec![a], io(b.clone()))),
        ],
        result: io(b.clone()),
        body: Match(
            Box::new(Expr::name("m")),
            vec![
                Arm(
                    "Done".into(),
                    vec!["x".into()],
                    Expr::name("f").call(vec![Expr::name("x")]),
                ),
                Arm(
                    "Fail".into(),
                    vec!["s".into()],
                    request("Fail", vec![Expr::name("s")]),
                ),
                Arm("Read".into(), vec!["k".into()], request("Read", vec![read])),
                Arm(
                    "Write".into(),
                    vec!["c".into(), "s".into(), "k".into()],
                    request("Write", vec![Expr::name("c"), Expr::name("s"), write]),
                ),
            ],
        ),
    }
}
