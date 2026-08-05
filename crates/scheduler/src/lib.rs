//! Task scheduler.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod scheduler;

pub use scheduler::{ScheduledTask, Scheduler};