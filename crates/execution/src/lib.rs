//! Order execution engine with idempotency, retry, and circuit breakers.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod engine;
pub mod error;
pub mod idempotency;
pub mod circuit_breaker;

pub use engine::ExecutionEngine;
pub use error::{ExecutionError, Result};
pub use idempotency::IdempotencyStore;
pub use circuit_breaker::CircuitBreaker;