use std::fmt;

use serde::{Deserialize, Serialize};

use crate::factor::divide_rounded;
use crate::{Factor, Rounding, SawoError, Unit, UnitCode, UnitRegistry};

/// An integer amount together with the unit it is measured in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quantity {
    amount: i64,
    unit: UnitCode,
}

impl Quantity {
    /// Creates a quantity.
    pub fn new(amount: i64, unit: UnitCode) -> Self {
        Self { amount, unit }
    }

    /// The amount in the given unit.
    pub fn amount(&self) -> i64 {
        self.amount
    }

    /// The unit code.
    pub fn unit(&self) -> &UnitCode {
        &self.unit
    }

    /// Returns `true` when the amount is zero.
    pub fn is_zero(&self) -> bool {
        self.amount == 0
    }

    /// Adds two quantities in the same unit.
    pub fn add(&self, other: &Quantity) -> Result<Quantity, SawoError> {
        self.ensure_same_unit(other)?;
        let amount = self.amount.checked_add(other.amount).ok_or(SawoError::Overflow)?;
        Ok(Self::new(amount, self.unit.clone()))
    }

    /// Subtracts `other` from `self`, requiring the same unit.
    pub fn sub(&self, other: &Quantity) -> Result<Quantity, SawoError> {
        self.ensure_same_unit(other)?;
        let amount = self.amount.checked_sub(other.amount).ok_or(SawoError::Overflow)?;
        Ok(Self::new(amount, self.unit.clone()))
    }

    /// Multiplies the amount by a positive factor, rounding once.
    pub fn scale(&self, factor: Factor, rounding: Rounding) -> Result<Quantity, SawoError> {
        let numerator = i128::from(self.amount) * i128::from(factor.numerator());
        let denominator = i128::from(factor.denominator());
        let amount = divide_rounded(numerator, denominator, rounding)?;
        Ok(Self::new(amount, self.unit.clone()))
    }

    /// Converts the amount to the dimension's base unit.
    pub fn to_base(&self, registry: &UnitRegistry) -> Result<i64, SawoError> {
        let base = UnitCode::new(registry.require(&self.unit)?.dimension().base_unit())?;
        self.convert_to(registry, &base, Rounding::HalfUp)
            .map(|quantity| quantity.amount())
    }

    /// Converts the amount to `target`, rounding once at the end.
    pub fn convert_to(
        &self,
        registry: &UnitRegistry,
        target: &UnitCode,
        rounding: Rounding,
    ) -> Result<Quantity, SawoError> {
        let source = registry.require(&self.unit)?;
        let destination = registry.require(target)?;
        self.convert_with(source, destination, rounding)
    }

    /// Converts to a unit object, requiring the same dimension.
    pub fn convert_to_unit(
        &self,
        registry: &UnitRegistry,
        target: &Unit,
        rounding: Rounding,
    ) -> Result<Quantity, SawoError> {
        let source = registry.require(&self.unit)?;
        self.convert_with(source, target, rounding)
    }

    fn convert_with(&self, source: &Unit, target: &Unit, rounding: Rounding) -> Result<Quantity, SawoError> {
        if source.dimension() != target.dimension() {
            return Err(SawoError::DimensionMismatch {
                from: source.dimension().to_string(),
                to: target.dimension().to_string(),
            });
        }

        let numerator = i128::from(self.amount)
            * i128::from(source.factor().numerator())
            * i128::from(target.factor().denominator());
        let denominator = i128::from(source.factor().denominator()) * i128::from(target.factor().numerator());
        let amount = divide_rounded(numerator, denominator, rounding)?;

        Ok(Self::new(amount, target.code().clone()))
    }

    fn ensure_same_unit(&self, other: &Quantity) -> Result<(), SawoError> {
        if self.unit != other.unit {
            return Err(SawoError::UnitMismatch {
                left: self.unit.to_string(),
                right: other.unit.to_string(),
            });
        }
        Ok(())
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.amount, self.unit)
    }
}
