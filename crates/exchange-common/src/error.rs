//! Error types for exchange operations.

/// Errors that can occur during exchange communication.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExchangeError {
    /// The WebSocket connection failed.
    #[error("websocket error: {0}")]
    WebSocket(String),
    /// The REST API returned an error.
    #[error("rest api error: {status}: {message}")]
    Rest {
        /// The HTTP status code.
        status: u16,
        /// The error message.
        message: String,
    },
    /// The exchange response could not be parsed.
    #[error("parse error: {0}")]
    Parse(String),
    /// Authentication failed.
    #[error("authentication failed: {0}")]
    Auth(String),
    /// The rate limit was exceeded.
    #[error("rate limit exceeded")]
    RateLimit,
    /// The order was rejected by the exchange.
    #[error("order rejected: {0}")]
    OrderRejected(String),
    /// A network timeout occurred.
    #[error("timeout: {0}")]
    Timeout(String),
    /// The exchange is under maintenance.
    #[error("exchange maintenance: {0}")]
    Maintenance(String),
}

/// Convenience alias.
pub type Result<T> = std::result::Result<T, ExchangeError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display() {
        let err = ExchangeError::OrderRejected("insufficient balance".into());
        assert!(err.to_string().contains("insufficient balance"));
    }
}