//! Backtesting engine.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod engine;
pub mod result;

pub use engine::BacktestEngine;
pub use result::{BacktestResult, TradeRecord};