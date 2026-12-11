use serde::{Deserialize, Serialize};

use crate::{Dimension, Factor, SawoError, UnitCode};

/// One registered unit: a code, the dimension it measures, and its factor to
/// the dimension's base unit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    code: UnitCode,
    dimension: Dimension,
    factor: Factor,
}

impl Unit {
    /// Creates a unit.
    pub fn new(code: UnitCode, dimension: Dimension, factor: Factor) -> Self {
        Self {
            code,
            dimension,
            factor,
        }
    }

    /// The unit code.
    pub fn code(&self) -> &UnitCode {
        &self.code
    }

    /// The measured dimension.
    pub fn dimension(&self) -> Dimension {
        self.dimension
    }

    /// How many base units one of this unit holds.
    pub fn factor(&self) -> Factor {
        self.factor
    }
}

impl TryFrom<(&str, Dimension, i64, i64)> for Unit {
    type Error = SawoError;

    fn try_from(value: (&str, Dimension, i64, i64)) -> Result<Self, Self::Error> {
        let (code, dimension, numerator, denominator) = value;
        Ok(Self::new(
            UnitCode::new(code)?,
            dimension,
            Factor::new(numerator, denominator)?,
        ))
    }
}
