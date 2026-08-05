//! Execution engine errors.

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExecutionError {
    #[error("order already submitted: {0}")]
    DuplicateOrder(String),
    #[error("circuit breaker open for exchange {0}")]
    CircuitBreakerOpen(String),
    #[error("retry exhausted for order {0}")]
    RetryExhausted(String),
    #[error("risk check failed: {0}")]
    RiskCheckFailed(String),
    #[error("exchange error: {0}")]
    Exchange(String),
}
pub type Result<T> = std::result::Result<T, ExecutionError>;