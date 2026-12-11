use std::fmt;

use serde::{Deserialize, Serialize};

/// A physical quantity a unit measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dimension {
    /// Mass, with gram as the base unit.
    Mass,
    /// Volume, with millilitre as the base unit.
    Volume,
    /// A counted number, with piece as the base unit.
    Count,
    /// Duration, with second as the base unit.
    Time,
    /// Length, with millimetre as the base unit.
    Length,
}

impl Dimension {
    /// The base unit code for this dimension.
    pub fn base_unit(self) -> &'static str {
        match self {
            Self::Mass => "g",
            Self::Volume => "ml",
            Self::Count => "pcs",
            Self::Time => "s",
            Self::Length => "mm",
        }
    }
}

impl fmt::Display for Dimension {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Mass => "mass",
            Self::Volume => "volume",
            Self::Count => "count",
            Self::Time => "time",
            Self::Length => "length",
        })
    }
}
