use serde::{Deserialize, Serialize};

use crate::SawoError;

/// A ratio that turns one unit into another.
///
/// The factor is the number of base units in one measured unit, so `kg` is
/// `1000/1` and `mg` is `1/1000`. Both parts are positive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Factor {
    numerator: i64,
    denominator: i64,
}

impl Factor {
    /// Creates a factor from a positive numerator and denominator.
    pub fn new(numerator: i64, denominator: i64) -> Result<Self, SawoError> {
        if numerator <= 0 || denominator <= 0 {
            return Err(SawoError::InvalidFactor { numerator, denominator });
        }
        Ok(Self { numerator, denominator })
    }

    /// A factor of one.
    pub fn one() -> Self {
        Self {
            numerator: 1,
            denominator: 1,
        }
    }

    /// The numerator.
    pub fn numerator(self) -> i64 {
        self.numerator
    }

    /// The denominator.
    pub fn denominator(self) -> i64 {
        self.denominator
    }
}

/// How a fractional base unit is rounded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rounding {
    /// Round half away from zero.
    #[default]
    HalfUp,
    /// Round half to the nearest even integer.
    HalfEven,
    /// Truncate toward zero.
    Down,
    /// Round away from zero whenever there is a remainder.
    Up,
}

pub(crate) fn divide_rounded(numerator: i128, denominator: i128, rounding: Rounding) -> Result<i64, SawoError> {
    debug_assert!(denominator > 0, "denominator must be positive");
    let negative = numerator.is_negative();
    let magnitude = numerator.unsigned_abs();
    let denominator = u128::try_from(denominator).map_err(|_| SawoError::Overflow)?;
    let quotient = magnitude / denominator;
    let remainder = magnitude % denominator;
    let mut rounded = quotient;

    if remainder != 0 {
        let bump = match rounding {
            Rounding::Down => false,
            Rounding::Up => true,
            Rounding::HalfUp => remainder * 2 >= denominator,
            Rounding::HalfEven => {
                let doubled = remainder * 2;
                doubled > denominator || (doubled == denominator && quotient % 2 == 1)
            }
        };
        if bump {
            rounded += 1;
        }
    }

    let magnitude = i128::try_from(rounded).map_err(|_| SawoError::Overflow)?;
    let signed = if negative {
        magnitude.checked_neg().ok_or(SawoError::Overflow)?
    } else {
        magnitude
    };
    i64::try_from(signed).map_err(|_| SawoError::Overflow)
}
