//! Persistent storage for orders, trades, and positions.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod storage;
pub mod error;

pub use storage::Storage;
pub use error::{StorageError, Result};