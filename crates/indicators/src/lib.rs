//! Technical indicators with SIMD-friendly computation.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod sma;
pub mod ema;
pub mod rsi;
pub mod atr;

pub use sma::Sma;
pub use ema::Ema;
pub use rsi::Rsi;
pub use atr::Atr;