//! Market data streaming with reconnection and sequence validation.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod stream;
pub mod sequence;
pub mod error;

pub use stream::MarketDataStream;
pub use sequence::SequenceTracker;
pub use error::{MarketDataError, Result};