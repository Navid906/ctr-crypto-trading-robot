//! Core domain types, identifiers, and primitives for the CTR trading platform.
//!
//! This crate contains the fundamental building blocks shared across all
//! CTR components: identifiers, market symbols, order types, and validation
//! primitives. It has zero dependency on infrastructure (no tokio, no I/O)
//! so it can be used in every layer of the stack.

// Test code uses standard Rust test idioms (unwrap/expect/panic) which are
// strictly forbidden in production code by the workspace lints.
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

pub mod error;
pub mod id;
pub mod order;
pub mod side;
pub mod symbol;
pub mod time;

pub use error::{Error, Result};
pub use id::{
    AccountId, ClientOrderId, ExchangeOrderId, OrderId, PositionId, StrategyId, TradeId,
};
pub use order::{Order, OrderRequest, OrderStatus, OrderType, TimeInForce};
pub use side::Side;
pub use symbol::Symbol;
pub use time::ExchangeTimestamp;