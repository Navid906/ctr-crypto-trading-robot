//! Market data errors.

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MarketDataError {
    #[error("websocket disconnected: {0}")]
    Disconnected(String),
    #[error("sequence gap detected: expected {expected}, got {got}")]
    SequenceGap { expected: u64, got: u64 },
    #[error("reconnect attempts exceeded: {0}")]
    ReconnectFailed(String),
    #[error("parse error: {0}")]
    Parse(String),
    #[error("timeout: {0}")]
    Timeout(String),
}
pub type Result<T> = std::result::Result<T, MarketDataError>;