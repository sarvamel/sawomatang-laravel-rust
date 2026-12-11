use std::fmt;

use serde::{Deserialize, Serialize};

use crate::SawoError;

/// A short, lowercase unit code such as `g`, `kg`, `ml`, `l`, or `pcs`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct UnitCode(String);

impl UnitCode {
    /// Creates a code from 1 to 16 bytes, trimmed and lowercased.
    pub fn new(code: impl Into<String>) -> Result<Self, SawoError> {
        let code = code.into().trim().to_ascii_lowercase();
        if code.is_empty() || code.len() > 16 {
            return Err(SawoError::InvalidUnitCode { code });
        }
        if !code.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_') {
            return Err(SawoError::InvalidUnitCode { code });
        }
        Ok(Self(code))
    }

    /// The normalized code.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for UnitCode {
    type Error = SawoError;

    fn try_from(code: String) -> Result<Self, Self::Error> {
        Self::new(code)
    }
}

impl From<UnitCode> for String {
    fn from(code: UnitCode) -> Self {
        code.0
    }
}

impl fmt::Display for UnitCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
