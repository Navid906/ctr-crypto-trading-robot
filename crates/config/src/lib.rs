//! Configuration management for CTR.
//!
//! Provides typed, validated configuration loading from TOML files with
//! environment-variable overrides and hot-reload support via file watching.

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
pub mod hot_reload;
pub mod model;
pub mod source;

pub use error::{Error, Result};
pub use hot_reload::{HotReloadHandle, ReloadNotifier};
pub use model::{AppConfig, ConfigValue, ExchangeConfig, RiskConfig};
pub use source::{EnvSource, FileSource, Source};