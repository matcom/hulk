use super::{BINARY64, Number, digits};
use rug::Float;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::fmt;

const NAN: u64 = 0x7ff8_0000_0000_0000;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Payload {
    Integer(String),
    Binary64(String),
}

impl Number {
    fn integer_digits(&self) -> Option<String> {
        if !self.0.is_integer() || (self.is_zero() && self.0.is_sign_negative()) {
            return None;
        }
        self.0.to_integer().map(|n| n.to_string())
    }
}

impl Serialize for Number {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let payload = if let Some(decimal) = self.integer_digits() {
            Payload::Integer(decimal)
        } else {
            let bits = if self.is_nan() {
                NAN
            } else {
                self.0.to_f64().to_bits()
            };
            Payload::Binary64(format!("{bits:016x}"))
        };
        payload.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Number {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Payload::deserialize(deserializer)? {
            Payload::Integer(s) => {
                let magnitude = s.strip_prefix('-').unwrap_or(&s);
                if !digits(magnitude) || (s != "0" && magnitude.starts_with('0')) {
                    return Err(D::Error::custom("noncanonical integer"));
                }
                let n = magnitude.parse::<Self>().map_err(D::Error::custom)?;
                Ok(if s.starts_with('-') { -n } else { n })
            }
            Payload::Binary64(s) => {
                if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
                    return Err(D::Error::custom("noncanonical binary64 digits"));
                }
                let bits = u64::from_str_radix(&s, 16).map_err(D::Error::custom)?;
                let n = f64::from_bits(bits);
                if (n.is_nan() && bits != NAN) || (n.fract() == 0.0 && bits != (-0.0f64).to_bits())
                {
                    return Err(D::Error::custom("noncanonical binary64 value"));
                }
                Ok(Self(Float::with_val(BINARY64, n)))
            }
        }
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(decimal) = self.integer_digits() {
            let magnitude = decimal.trim_start_matches('-');
            if magnitude.len() <= 21 {
                return f.write_str(&decimal);
            }
            if decimal.starts_with('-') {
                f.write_str("-")?;
            }
            // Decimal integers have at least 22 ASCII digits here.
            let (first, rest) = magnitude.split_at(1);
            f.write_str(first)?;
            let rest = rest.trim_end_matches('0');
            if !rest.is_empty() {
                write!(f, ".{rest}")?;
            }
            write!(f, "e{}", magnitude.len() - 1)
        } else if self.is_zero() {
            f.write_str("-0")
        } else {
            // Nonintegral values are exactly binary64 and below 2^52.
            f.write_str(ryu_js::Buffer::new().format(self.0.to_f64()))
        }
    }
}
