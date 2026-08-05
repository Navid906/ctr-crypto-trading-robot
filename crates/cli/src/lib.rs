//! CTR command-line interface.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod cli;

pub use cli::{Cli, Commands};