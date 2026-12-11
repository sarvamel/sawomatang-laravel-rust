use crate::{Dimension, Factor, Quantity, Rounding, SawoError, Unit, UnitCode};

/// The units an application knows about.
///
/// [`UnitRegistry::standard`] registers the base units and the common metric
/// and time units used by the cafe packages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitRegistry {
    units: Vec<Unit>,
}

impl UnitRegistry {
    /// An empty registry.
    pub fn empty() -> Self {
        Self { units: Vec::new() }
    }

    /// A registry with `mg`, `g`, `kg`, `ml`, `l`, `pcs`, `s`, `min`, `h`, `mm`,
    /// `cm`, and `m`.
    pub fn standard() -> Self {
        let mut registry = Self::empty();
        let units = [
            ("mg", Dimension::Mass, 1, 1000),
            ("g", Dimension::Mass, 1, 1),
            ("kg", Dimension::Mass, 1000, 1),
            ("ml", Dimension::Volume, 1, 1),
            ("l", Dimension::Volume, 1000, 1),
            ("pcs", Dimension::Count, 1, 1),
            ("s", Dimension::Time, 1, 1),
            ("min", Dimension::Time, 60, 1),
            ("h", Dimension::Time, 3600, 1),
            ("mm", Dimension::Length, 1, 1),
            ("cm", Dimension::Length, 10, 1),
            ("m", Dimension::Length, 1000, 1),
        ];

        for (code, dimension, numerator, denominator) in units {
            registry
                .register(Unit::try_from((code, dimension, numerator, denominator)).expect("standard units are valid"))
                .expect("standard units are unique");
        }

        registry
    }

    /// Adds a unit, rejecting a code that already exists.
    pub fn register(&mut self, unit: Unit) -> Result<(), SawoError> {
        if self.unit(unit.code()).is_some() {
            return Err(SawoError::DuplicateUnit {
                code: unit.code().to_string(),
            });
        }
        self.units.push(unit);
        Ok(())
    }

    /// Looks up a unit by code.
    pub fn unit(&self, code: &UnitCode) -> Option<&Unit> {
        self.units.iter().find(|unit| unit.code() == code)
    }

    /// Looks up a unit by code, or returns [`SawoError::UnknownUnit`].
    pub fn require(&self, code: &UnitCode) -> Result<&Unit, SawoError> {
        self.unit(code)
            .ok_or_else(|| SawoError::UnknownUnit { code: code.to_string() })
    }

    /// Every registered unit.
    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// Converts a quantity to another registered unit.
    pub fn convert(&self, quantity: &Quantity, target: &UnitCode, rounding: Rounding) -> Result<Quantity, SawoError> {
        quantity.convert_to(self, target, rounding)
    }

    /// The factor that turns `from` into `to`, or an error when the dimensions
    /// differ.
    pub fn factor_between(&self, from: &UnitCode, to: &UnitCode) -> Result<Factor, SawoError> {
        let source = self.require(from)?;
        let target = self.require(to)?;

        if source.dimension() != target.dimension() {
            return Err(SawoError::DimensionMismatch {
                from: source.dimension().to_string(),
                to: target.dimension().to_string(),
            });
        }

        let numerator =
            i64::try_from(i128::from(source.factor().numerator()) * i128::from(target.factor().denominator()))
                .map_err(|_| SawoError::Overflow)?;
        let denominator =
            i64::try_from(i128::from(source.factor().denominator()) * i128::from(target.factor().numerator()))
                .map_err(|_| SawoError::Overflow)?;

        Factor::new(numerator, denominator)
    }
}
