//! Shared implementation of Appendix D. Keep the MPFR value private so every
//! operation starts from an exact HULK value and finishes on the same grid.
mod codec;
mod range;

pub use range::{Index, Range, RangeError};

use rug::Float;
use rug::float::Round;
use rug::ops::{CompleteRound, Pow};
use std::{cmp::Ordering, fmt, ops::Neg, str::FromStr};

/// An implementation budget, independent of HULK execution failures.
pub const MAX_INTEGER_BITS: i32 = 1 << 20;
const BINARY64: u32 = 53;

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Number(Float);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidNumeral,
    ResourceLimit,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidNumeral => "invalid unsigned decimal numeral",
            Self::ResourceLimit => "HULK tool exceeded its integer bit budget",
        })
    }
}

impl std::error::Error for Error {}

// Rounding toward zero preserves the exact binade, even just below a power
// of two. MPFR overflow toward zero saturates at its largest finite value,
// which also exceeds our budget. Only the exponent of this probe is used.
fn rounded<T>(expression: impl Fn() -> Result<T, Error>) -> Result<Number, Error>
where
    T: CompleteRound<Completed = Float, Prec = u32, Round = Round, Ordering = Ordering>,
{
    let (probe, _) = expression()?.complete_round(2, Round::Zero);
    let exponent = probe.get_exp().unwrap_or_default();
    if exponent > MAX_INTEGER_BITS {
        return Err(Error::ResourceLimit);
    }
    // With p = exponent the last significand bit has weight one.
    let precision = exponent.max(BINARY64 as i32) as u32;
    let (mut value, direction) = expression()?.complete_round(precision, Round::Nearest);
    if value.get_exp().is_some_and(|e| e > MAX_INTEGER_BITS) {
        return Err(Error::ResourceLimit);
    }
    if value.is_normal() && precision == BINARY64 {
        // Preserve the direction of the first rounding across subnormal ties.
        value.subnormalize_ieee_round(direction, Round::Nearest);
    }
    Ok(Number(value))
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

impl FromStr for Number {
    type Err = Error;

    /// Parse a source numeral. A leading minus is a separate operator.
    fn from_str(s: &str) -> Result<Self, Error> {
        let coefficient = if let Some((c, e)) = s.split_once(['e', 'E']) {
            if !digits(e.strip_prefix(['+', '-']).unwrap_or(e)) {
                return Err(Error::InvalidNumeral);
            }
            c
        } else {
            s
        };
        let valid = match coefficient.split_once('.') {
            Some((whole, fraction)) => digits(whole) && digits(fraction),
            None => digits(coefficient),
        };
        if !valid {
            return Err(Error::InvalidNumeral);
        }
        rounded(|| Float::parse(s).map_err(|_| Error::InvalidNumeral))
    }
}

impl From<i32> for Number {
    fn from(value: i32) -> Self {
        Self(Float::with_val(BINARY64, value))
    }
}

impl Neg for Number {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Number {
    pub fn is_finite(&self) -> bool {
        self.0.is_finite()
    }

    pub fn is_nan(&self) -> bool {
        self.0.is_nan()
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    pub fn plus(&self, rhs: &Self) -> Result<Self, Error> {
        rounded(|| Ok(&self.0 + &rhs.0))
    }

    pub fn minus(&self, rhs: &Self) -> Result<Self, Error> {
        rounded(|| Ok(&self.0 - &rhs.0))
    }

    pub fn times(&self, rhs: &Self) -> Result<Self, Error> {
        rounded(|| Ok(&self.0 * &rhs.0))
    }

    pub fn divide(&self, rhs: &Self) -> Result<Self, Error> {
        rounded(|| Ok(&self.0 / &rhs.0))
    }

    /// Rug dispatches % to mpfr_fmod, which truncates the exact quotient.
    pub fn remainder(&self, rhs: &Self) -> Result<Self, Error> {
        rounded(|| Ok(&self.0 % &rhs.0))
    }

    pub fn power(&self, rhs: &Self) -> Result<Self, Error> {
        rounded(|| Ok((&self.0).pow(&rhs.0)))
    }
}
