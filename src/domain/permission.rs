use crate::domain::error::RbacError;
use std::fmt;

/// A validated permission identifier (e.g. `"users:read"`, `"orders:*"`, or `"*"`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Permission(String);

impl Permission {
    /// Creates a new `Permission` after validating that it is non-empty and trimmed.
    pub fn new(code: impl Into<String>) -> Result<Self, RbacError> {
        let code = code.into();
        let trimmed = code.trim();
        if trimmed.is_empty() {
            return Err(RbacError::InvalidInput(
                "permission code cannot be empty".to_string(),
            ));
        }
        if trimmed != code {
            return Err(RbacError::InvalidInput(
                "permission code cannot have leading or trailing whitespace".to_string(),
            ));
        }
        Ok(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Checks whether this permission grants `required`.
    ///
    /// Supports exact matches, global wildcard `"*"`, and prefix wildcards like `"users:*"`.
    pub fn grants(&self, required: &Permission) -> bool {
        if self.0 == "*" || self.0 == required.0 {
            return true;
        }
        if let Some(prefix) = self.0.strip_suffix(":*") {
            return required
                .0
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with(':'));
        }
        false
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<&str> for Permission {
    type Error = RbacError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

