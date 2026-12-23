//! All supported constructors are nullary or unary. Track coverage separately
//! for each constructor so that a payload literal never covers its siblings.
use crate::{Diagnostic, Span, Type, Value, lexer::Kind, parser::Pattern};
use num_bigint::BigInt;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize)]
pub(crate) struct CheckedPattern {
    span: Span,
    site: Span,
    #[serde(rename = "type")]
    ty: Type,
    #[serde(flatten)]
    test: Test,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Test {
    Wildcard,
    Binding {
        name: String,
        slot: usize,
        binding: Span,
    },
    Constructor {
        name: Tag,
        argument: Option<Box<CheckedPattern>>,
    },
    Int {
        #[serde(serialize_with = "crate::check::serialize_int")]
        value: BigInt,
    },
    Number {
        #[serde(serialize_with = "crate::check::serialize_number")]
        value: f64,
    },
    Text {
        value: String,
    },
    Boolean {
        value: bool,
    },
    Unit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(crate) enum Tag {
    Some,
    None,
    Ok,
    Err,
}

impl Tag {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "Some" => Some(Self::Some),
            "None" => Some(Self::None),
            "Ok" => Some(Self::Ok),
            "Err" => Some(Self::Err),
            _ => None,
        }
    }

    pub fn subjects(self) -> &'static [Type] {
        use Type::*;
        match self {
            Self::Some | Self::None => &[Line],
            Self::Ok | Self::Err => &[Conversion, Division, SteppedRange],
        }
    }

    // A binding may have a unique type before its supplier is known.
    // Some always yields String. Ok and Err each admit several payloads.
    pub fn common_payload(self) -> Option<Type> {
        let mut types = self.subjects().iter().filter_map(|ty| self.payload(ty));
        let first = types.next()?;
        types.all(|ty| ty == first).then_some(first)
    }

    pub fn payload(self, ty: &Type) -> Option<Type> {
        use Type::*;
        match (self, ty) {
            (_, Union(types)) => types
                .iter()
                .filter_map(|t| self.payload(t))
                .reduce(|a, b| a.join(&b)),
            (Self::Some, Line) => Some(String),
            (Self::Ok, Conversion | Division) => Some(Int),
            (Self::Ok, SteppedRange) => Some(Range),
            (Self::Err, Conversion) => Some(ConversionError),
            (Self::Err, Division) => Some(DivisionByZero),
            (Self::Err, SteppedRange) => Some(ZeroStep),
            _ => None,
        }
    }
}

impl<'a> Pattern<'a> {
    pub fn bound(&self, ty: Option<Type>) -> Option<(&'a str, Option<Type>)> {
        if let Some(name) = self.binding {
            return Some((name.text, ty));
        }
        let tag = Tag::named(self.token.text)?;
        let payload = ty
            .and_then(|t| tag.payload(&t))
            .or_else(|| tag.common_payload());
        self.inner.as_ref()?.bound(payload)
    }

    pub fn candidates(&self) -> &'static [Type] {
        use Type::*;
        if let Some(tag) = Tag::named(self.token.text) {
            return tag.subjects();
        }
        match self.token.text {
            "true" | "false" => &[Boolean],
            "(" => &[Unit],
            _ => match self.token.kind {
                Kind::Text(_) => &[String],
                Kind::Number(_) if self.token.text.bytes().all(|c| c.is_ascii_digit()) => {
                    &[Number, Int]
                }
                Kind::Number(_) => &[Number],
                _ => &[],
            },
        }
    }

    pub fn check(&self, ty: &Type, slot: usize) -> Result<CheckedPattern, Diagnostic> {
        let site = self.token.span;
        let incompatible = || {
            self.span.error(
                "check",
                "pattern_type",
                format!("pattern cannot match {ty}"),
            )
        };
        let candidates = self.candidates();
        // Integer spelling defaults to Number if both types are available.
        let matched = if candidates == [Type::Number, Type::Int] && ty.accepts(&Type::Number) {
            Type::Number
        } else if candidates.is_empty() {
            ty.clone()
        } else {
            candidates
                .iter()
                .filter(|t| ty.accepts(t))
                .cloned()
                .reduce(|a, b| a.join(&b))
                .ok_or_else(incompatible)?
        };
        let text = self.token.text;
        let test = match text {
            "_" => Test::Wildcard,
            "true" | "false" => Test::Boolean {
                value: text == "true",
            },
            "(" => Test::Unit,
            "?" => {
                let name = self.binding.ok_or_else(incompatible)?;
                Test::Binding {
                    name: name.text.into(),
                    slot,
                    binding: name.span,
                }
            }
            _ => match &self.token.kind {
                Kind::Text(s) => Test::Text { value: s.clone() },
                Kind::Number(n) => {
                    if matched == Type::Int {
                        let value = text.parse::<BigInt>().map_err(|_| incompatible())?;
                        Test::Int {
                            value: if self.negative { -value } else { value },
                        }
                    } else {
                        Test::Number {
                            value: if self.negative { -n } else { *n },
                        }
                    }
                }
                _ => {
                    let name = Tag::named(text).ok_or_else(|| {
                        site.error(
                            "check",
                            "unknown_constructor",
                            format!("unknown constructor {text}"),
                        )
                    })?;
                    let argument = match (name, self.inner.as_ref()) {
                        (Tag::None, None) => None,
                        (Tag::None, _) | (_, None) => {
                            return Err(site.error(
                                "check",
                                "arity",
                                format!("wrong number of arguments for {text}"),
                            ));
                        }
                        (_, Some(inner)) => Some(Box::new(
                            inner.check(&name.payload(&matched).ok_or_else(incompatible)?, slot)?,
                        )),
                    };
                    Test::Constructor { name, argument }
                }
            },
        };
        Ok(CheckedPattern {
            span: self.span,
            site,
            ty: matched,
            test,
        })
    }
}

impl CheckedPattern {
    pub fn matches(&self, value: &Value, locals: &mut Vec<Option<Value>>) -> bool {
        match (&self.test, value) {
            (Test::Wildcard, _) => true,
            (Test::Binding { slot, .. }, _) if *slot == locals.len() => {
                locals.push(Some(value.clone()));
                true
            }
            (Test::Int { value }, Value::Int(n)) => value == n.as_ref(),
            (Test::Number { value }, Value::Number(n)) => value == n,
            (Test::Text { value }, Value::Text(s)) => value == s.as_ref(),
            (Test::Boolean { value }, Value::Boolean(b)) => value == b,
            (Test::Unit, Value::Unit) => true,
            (
                Test::Constructor {
                    name: Tag::None,
                    argument: None,
                },
                Value::Line(None),
            ) => true,
            (
                Test::Constructor {
                    name: Tag::Some,
                    argument: Some(p),
                },
                Value::Line(Some(s)),
            ) => p.matches(&Value::Text(s.clone()), locals),
            (
                Test::Constructor {
                    name: Tag::Ok,
                    argument: Some(p),
                },
                Value::Checked(Ok(v)),
            ) => p.matches(v, locals),
            (
                Test::Constructor {
                    name: Tag::Err,
                    argument: Some(p),
                },
                Value::Checked(Err(e)),
            ) => p.matches(&Value::Error(e.clone()), locals),
            _ => false,
        }
    }
}

#[derive(Default)]
pub(crate) struct Coverage {
    all: bool,
    constructors: BTreeMap<Tag, Coverage>,
    booleans: [bool; 2],
    unit: bool,
    integers: BTreeSet<BigInt>,
    numbers: BTreeSet<u64>,
    strings: BTreeSet<String>,
}

impl Coverage {
    pub fn complete(&self, ty: &Type) -> bool {
        use Type::*;
        let covered = |tag: Tag| {
            self.constructors.get(&tag).is_some_and(|c| {
                tag.payload(ty)
                    .map_or(c.all, |payload| c.complete(&payload))
            })
        };
        self.all
            || match ty {
                Union(types) => types.iter().all(|t| self.complete(t)),
                Boolean => self.booleans == [true, true],
                Unit => self.unit,
                Line => covered(Tag::Some) && covered(Tag::None),
                Conversion | Division | SteppedRange => covered(Tag::Ok) && covered(Tag::Err),
                _ => false,
            }
    }

    // Test usefulness even for guarded arms, but record only unguarded ones.
    pub fn add(&mut self, p: &CheckedPattern, guarded: bool) -> bool {
        if self.complete(&p.ty) {
            return false;
        }
        let mark = |seen: &mut bool| {
            let fresh = !*seen;
            *seen |= !guarded;
            fresh
        };
        match &p.test {
            Test::Binding { .. } | Test::Wildcard => mark(&mut self.all),
            Test::Constructor { name, argument } => {
                let child = self.constructors.entry(*name).or_default();
                match argument {
                    Some(inner) => child.add(inner, guarded),
                    None => mark(&mut child.all),
                }
            }
            Test::Unit => mark(&mut self.unit),
            Test::Boolean { value } => mark(&mut self.booleans[usize::from(*value)]),
            Test::Int { value } => {
                !self.integers.contains(value) && (guarded || self.integers.insert(value.clone()))
            }
            Test::Number { value } => {
                let key = if *value == 0.0 { 0 } else { value.to_bits() };
                !self.numbers.contains(&key) && (guarded || self.numbers.insert(key))
            }
            Test::Text { value } => {
                !self.strings.contains(value) && (guarded || self.strings.insert(value.clone()))
            }
        }
    }
}
