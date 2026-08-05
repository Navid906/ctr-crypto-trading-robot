//! Strategy execution framework.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod strategy;
pub mod context;

pub use strategy::{Signal, Strategy, StrategyConfig, StrategyType};
pub use context::StrategyContext;