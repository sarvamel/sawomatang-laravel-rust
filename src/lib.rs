//! Units, dimensions, and conversion factors for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package keeps a Laravel for Rust [`SawomatangServiceProvider`] and adds
//! framework-independent unit primitives. Quantities are integer amounts with a
//! unit code; conversion uses exact rational factors and rounds once at the end.
//!
//! ```no_run
//! use laravel::Application;
//! use sawomatang_laravel::SawomatangServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SawomatangServiceProvider);
//!     })
//!     .create();
//! ```
//!
//! ```rust
//! use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};
//!
//! let registry = UnitRegistry::standard();
//! let grams = Quantity::new(1_250, UnitCode::new("g").unwrap());
//! let kilograms = grams
//!     .convert_to(&registry, &UnitCode::new("kg").unwrap(), Rounding::HalfUp)
//!     .unwrap();
//!
//! assert_eq!(kilograms.amount(), 1);
//! ```

mod dimension;
mod error;
mod factor;
mod provider;
mod quantity;
mod registry;
mod unit;
mod unit_code;

pub use dimension::Dimension;
pub use error::{SawoError, SawoResult};
pub use factor::{Factor, Rounding};
pub use provider::SawomatangServiceProvider;
pub use quantity::Quantity;
pub use registry::UnitRegistry;
pub use unit::Unit;
pub use unit_code::UnitCode;

/// The base unit codes the cafe packages use.
pub mod base {
    /// Mass.
    pub const MASS: &str = "g";
    /// Volume.
    pub const VOLUME: &str = "ml";
    /// Count.
    pub const COUNT: &str = "pcs";
    /// Time.
    pub const TIME: &str = "s";
    /// Length.
    pub const LENGTH: &str = "mm";
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(value: &str) -> UnitCode {
        UnitCode::new(value).unwrap()
    }

    #[test]
    fn kilograms_convert_to_exactly_one_thousand_grams() {
        let registry = UnitRegistry::standard();
        let quantity = Quantity::new(2, code("kg"));
        let converted = quantity.convert_to(&registry, &code("g"), Rounding::HalfUp).unwrap();

        assert_eq!(converted.amount(), 2_000);
        assert_eq!(converted.unit().as_str(), "g");
    }

    #[test]
    fn conversion_round_trips() {
        let registry = UnitRegistry::standard();
        let grams = Quantity::new(1_234, code("g"));
        let kilograms = grams.convert_to(&registry, &code("kg"), Rounding::HalfUp).unwrap();
        let back = kilograms.convert_to(&registry, &code("g"), Rounding::HalfUp).unwrap();

        assert_eq!(kilograms.amount(), 1);
        assert_eq!(back.amount(), 1_000);
    }

    #[test]
    fn millilitres_and_litres_convert() {
        let registry = UnitRegistry::standard();
        let litres = Quantity::new(3, code("l"));
        let millilitres = litres.convert_to(&registry, &code("ml"), Rounding::HalfUp).unwrap();

        assert_eq!(millilitres.amount(), 3_000);
    }

    #[test]
    fn mixed_dimensions_are_rejected() {
        let registry = UnitRegistry::standard();
        let grams = Quantity::new(10, code("g"));
        let error = grams.convert_to(&registry, &code("ml"), Rounding::HalfUp).unwrap_err();

        assert!(matches!(error, SawoError::DimensionMismatch { .. }));
    }

    #[test]
    fn adding_different_units_is_rejected() {
        let error = Quantity::new(1, code("kg"))
            .add(&Quantity::new(1, code("g")))
            .unwrap_err();

        assert!(matches!(error, SawoError::UnitMismatch { .. }));
    }

    #[test]
    fn scaling_rounds_once() {
        let quantity = Quantity::new(150, code("ml"));
        let scaled = quantity
            .scale(Factor::new(105, 100).unwrap(), Rounding::HalfUp)
            .unwrap();
        let rounded = Quantity::new(1, code("ml"))
            .scale(Factor::new(1, 2).unwrap(), Rounding::HalfUp)
            .unwrap();

        assert_eq!(scaled.amount(), 158);
        assert_eq!(rounded.amount(), 1);
    }

    #[test]
    fn conversion_honours_each_rounding_mode() {
        let registry = UnitRegistry::standard();
        let half = Quantity::new(500, code("mg"));

        assert_eq!(
            half.convert_to(&registry, &code("g"), Rounding::HalfUp)
                .unwrap()
                .amount(),
            1
        );
        assert_eq!(
            half.convert_to(&registry, &code("g"), Rounding::HalfEven)
                .unwrap()
                .amount(),
            0
        );
        assert_eq!(
            half.convert_to(&registry, &code("g"), Rounding::Down).unwrap().amount(),
            0
        );
        assert_eq!(
            half.convert_to(&registry, &code("g"), Rounding::Up).unwrap().amount(),
            1
        );

        let one_and_a_half = Quantity::new(1_500, code("mg"));

        assert_eq!(
            one_and_a_half
                .convert_to(&registry, &code("g"), Rounding::HalfEven)
                .unwrap()
                .amount(),
            2
        );
        assert_eq!(
            one_and_a_half
                .convert_to(&registry, &code("g"), Rounding::Down)
                .unwrap()
                .amount(),
            1
        );

        let negative = Quantity::new(-500, code("mg"));

        assert_eq!(
            negative
                .convert_to(&registry, &code("g"), Rounding::Up)
                .unwrap()
                .amount(),
            -1
        );
        assert_eq!(
            negative
                .convert_to(&registry, &code("g"), Rounding::Down)
                .unwrap()
                .amount(),
            0
        );
    }

    #[test]
    fn conversion_rejects_overflow() {
        let registry = UnitRegistry::standard();
        let error = Quantity::new(i64::MAX, code("kg"))
            .convert_to(&registry, &code("mg"), Rounding::HalfUp)
            .unwrap_err();

        assert!(matches!(error, SawoError::Overflow));
    }

    #[test]
    fn scaling_rejects_overflow() {
        let error = Quantity::new(i64::MAX, code("g"))
            .scale(Factor::new(1_000, 1).unwrap(), Rounding::Down)
            .unwrap_err();

        assert!(matches!(error, SawoError::Overflow));
    }

    #[test]
    fn unknown_units_are_rejected() {
        let registry = UnitRegistry::standard();
        let error = Quantity::new(1, code("kg"))
            .convert_to(&registry, &code("xyz"), Rounding::HalfUp)
            .unwrap_err();

        assert!(matches!(error, SawoError::UnknownUnit { .. }));
    }

    #[test]
    fn to_base_uses_the_dimension_base_unit() {
        let registry = UnitRegistry::standard();
        let quantity = Quantity::new(2, code("kg"));

        assert_eq!(quantity.to_base(&registry).unwrap(), 2_000);
    }

    #[test]
    fn malformed_codes_are_rejected() {
        assert!(UnitCode::new("").is_err());
        assert!(UnitCode::new("a b").is_err());
        assert!(UnitCode::new("x".repeat(17)).is_err());
        assert_eq!(UnitCode::new(" KG ").unwrap().as_str(), "kg");
    }

    #[test]
    fn duplicate_units_are_rejected() {
        let mut registry = UnitRegistry::empty();
        let unit = Unit::try_from(("g", Dimension::Mass, 1, 1)).unwrap();

        registry.register(unit.clone()).unwrap();
        assert!(matches!(
            registry.register(unit).unwrap_err(),
            SawoError::DuplicateUnit { .. }
        ));
    }
}
