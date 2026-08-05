//! Error types for configuration management.

/// Errors that can occur while loading or validating configuration.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The configuration file could not be read.
    #[error("failed to read config file '{path}': {message}")]
    Io {
        /// The path that failed to read.
        path: String,
        /// The underlying I/O message.
        message: String,
    },
    /// The configuration file failed to parse.
    #[error("failed to parse config file '{path}': {message}")]
    Parse {
        /// The path that failed to parse.
        path: String,
        /// The parse error message.
        message: String,
    },
    /// A configuration value failed validation.
    #[error("invalid config value '{key}': {message}")]
    Validation {
        /// The configuration key that failed.
        key: String,
        /// The validation failure message.
        message: String,
    },
    /// An environment variable reference is malformed.
    #[error("invalid environment override '{raw}': {message}")]
    EnvOverride {
        /// The malformed environment reference.
        raw: String,
        /// The failure message.
        message: String,
    },
    /// A required file watcher could not be created.
    #[error("failed to start hot-reload watcher: {0}")]
    Watcher(String),
}

/// Convenience alias for [`std::result::Result`] with the config [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_implements_std_error() {
        let err = Error::Validation {
            key: "risk.max_loss".into(),
            message: "must be positive".into(),
        };
        let dyn_err: &dyn std::error::Error = &err;
        let text = dyn_err.to_string();
        assert!(text.contains("risk.max_loss"));
    }

    #[test]
    fn io_error_round_trips() {
        let err = Error::Io {
            path: "config.toml".into(),
            message: "not found".into(),
        };
        assert_eq!(
            err.to_string(),
            "failed to read config file 'config.toml': not found"
        );
    }
}