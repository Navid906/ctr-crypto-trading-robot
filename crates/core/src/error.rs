//! Error types for the CTR core domain.

/// The unified error type for all core-domain operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// An identifier was empty or malformed.
    #[error("invalid identifier: {0}")]
    InvalidIdentifier(String),
    /// A symbol failed validation.
    #[error("invalid symbol: {0}")]
    InvalidSymbol(String),
    /// An order request failed validation.
    #[error("invalid order request: {0}")]
    InvalidOrder(String),
    /// A decimal quantity is negative or zero where positive is required.
    #[error("quantity must be positive, got {0}")]
    InvalidQuantity(String),
    /// A price is negative.
    #[error("price must be non-negative, got {0}")]
    InvalidPrice(String),
    /// The required field is missing.
    #[error("missing required field: {0}")]
    MissingField(&'static str),
    /// The value could not be parsed from its textual representation.
    #[error("failed to parse {what}: {value}")]
    Parse {
        /// What was being parsed.
        what: &'static str,
        /// The raw value that failed to parse.
        value: String,
    },
}

/// Convenience alias for [`std::result::Result`] with the core [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// Attempt to convert any error into a core [`Error`].
    ///
    /// This is useful at component boundaries where a subsystem produces its
    /// own error type that must be mapped into the core domain.
    pub fn from_boxed(err: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Self::Parse {
            what: "error",
            value: err.to_string(),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_implements_std_error() {
        let err = Error::InvalidSymbol("".to_string());
        let dyn_err: &dyn std::error::Error = &err;
        let _ = dyn_err.to_string();
    }

    #[test]
    fn parse_error_round_trips() {
        let err = Error::Parse {
            what: "order id",
            value: "abc".to_string(),
        };
        let text = err.to_string();
        assert_eq!(text, "failed to parse order id: abc");
    }

    #[test]
    fn from_boxed_maps_any_error() {
        let inner: Box<dyn std::error::Error + Send + Sync> = Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "boom",
        ));
        let err = Error::from_boxed(inner);
        assert!(matches!(
            err,
            Error::Parse {
                what: "error",
                ..
            }
        ));
    }
}