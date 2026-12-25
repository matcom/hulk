use super::{MAX_INTEGER_BITS, Number, codec::Payload, digits, rounded};
use rug::{Float, Integer};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::fmt;

/// The private Core natural number. Its representation cannot hold a
/// fraction or acquire a negative sign through the public API.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Index(Integer);

impl Index {
    pub fn first() -> Self {
        Self(Integer::new())
    }

    pub fn advance(&mut self) {
        self.0 += 1;
    }
}

impl Serialize for Index {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Payload::Integer(self.0.to_string()).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Index {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if let Payload::Integer(s) = Payload::deserialize(deserializer)?
            && digits(&s)
            && (s == "0" || !s.starts_with('0'))
        {
            return s.parse().map(Self).map_err(D::Error::custom);
        }
        Err(D::Error::custom("expected a canonical natural number"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeError {
    BadStart,
    BadEnd,
    BadStep,
    ZeroStep,
}

impl fmt::Display for RangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadStart => "nonfinite range start",
            Self::BadEnd => "nonfinite range end",
            Self::BadStep => "nonfinite range step",
            Self::ZeroStep => "zero range step",
        })
    }
}

impl std::error::Error for RangeError {}

#[derive(Clone, Debug, PartialEq)]
pub struct Range {
    start: Number,
    end: Number,
    step: Number,
}

impl Range {
    /// Validate after the caller has evaluated every supplied argument.
    pub fn validate(start: Number, end: Number, step: Option<Number>) -> Result<Self, RangeError> {
        let step = step.unwrap_or_else(|| Number::from(1));
        if !start.is_finite() {
            Err(RangeError::BadStart)
        } else if !end.is_finite() {
            Err(RangeError::BadEnd)
        } else if !step.is_finite() {
            Err(RangeError::BadStep)
        } else if step.is_zero() {
            Err(RangeError::ZeroStep)
        } else {
            Ok(Self { start, end, step })
        }
    }

    pub fn at(&self, index: &Index) -> Option<Number> {
        let bits = index.0.significant_digits::<bool>();
        let candidate = if bits == 0 {
            self.start.clone()
        } else {
            // The widest possible span is below 2^(MAX_INTEGER_BITS + 1)
            // and the smallest step is 2^-1074. Larger indices are past
            // the end, even before rounding. This also bounds the cast.
            if bits > MAX_INTEGER_BITS as usize + 1075 {
                return None;
            }
            let k = Float::with_val(bits as u32, &index.0);
            // MPFR fuses the product and sum in both evaluations. The only
            // possible error here is an over-budget result. Moving from a
            // valid start that far must already have crossed the finite end.
            rounded(|| Ok(k.mul_add_ref(&self.step.0, &self.start.0))).ok()?
        };
        let inside = if self.step.0.is_sign_negative() {
            candidate > self.end
        } else {
            candidate < self.end
        };
        inside.then_some(candidate)
    }

    pub fn iter(&self) -> impl Iterator<Item = Number> + '_ {
        let mut index = Index::first();
        std::iter::from_fn(move || {
            let value = self.at(&index)?;
            index.advance();
            Some(value)
        })
    }
}

impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Range({}, {}, {})", self.start, self.end, self.step)
    }
}

impl Serialize for Range {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        [&self.start, &self.end, &self.step].serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Range {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let [start, end, step] = <[Number; 3]>::deserialize(deserializer)?;
        Self::validate(start, end, Some(step)).map_err(D::Error::custom)
    }
}
