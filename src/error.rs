/// A `Result` whose error is [`SawoError`].
pub type SawoResult<T> = Result<T, SawoError>;

/// Why a unit operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum SawoError {
    /// A unit code was empty or longer than 16 bytes.
    #[error("a unit code must be 1 to 16 bytes, found `{code}`")]
    InvalidUnitCode {
        /// The rejected code.
        code: String,
    },
    /// No registered unit has the requested code.
    #[error("unit `{code}` is not registered")]
    UnknownUnit {
        /// The rejected code.
        code: String,
    },
    /// A unit code was registered twice.
    #[error("unit `{code}` is already registered")]
    DuplicateUnit {
        /// The duplicate code.
        code: String,
    },
    /// A conversion mixed dimensions such as mass and volume.
    #[error("cannot convert {from} to {to}")]
    DimensionMismatch {
        /// The source dimension.
        from: String,
        /// The target dimension.
        to: String,
    },
    /// An arithmetic operation mixed two different units.
    #[error("units `{left}` and `{right}` are different")]
    UnitMismatch {
        /// The left unit.
        left: String,
        /// The right unit.
        right: String,
    },
    /// A conversion factor was not positive.
    #[error("a conversion factor needs a positive numerator and denominator, found {numerator}/{denominator}")]
    InvalidFactor {
        /// The rejected numerator.
        numerator: i64,
        /// The rejected denominator.
        denominator: i64,
    },
    /// A scaling factor was not positive.
    #[error("a scale factor needs a positive numerator and denominator, found {numerator}/{denominator}")]
    InvalidScale {
        /// The rejected numerator.
        numerator: i64,
        /// The rejected denominator.
        denominator: i64,
    },
    /// A quantity was negative where the operation needs zero or more.
    #[error("quantity must be zero or more, found {amount}")]
    NegativeQuantity {
        /// The rejected amount.
        amount: i64,
    },
    /// The arithmetic result did not fit in `i64`.
    #[error("unit arithmetic overflowed")]
    Overflow,
    /// The framework failed.
    #[error("the unit store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for SawoError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}
