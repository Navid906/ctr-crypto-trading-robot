//! Configuration management for ACTP.
//!
//! Provides typed, validated configuration loading from TOML files with
//! environment-variable overrides and hot-reload support via file watching.

pub mod error;
pub mod hot_reload;
pub mod model;
pub mod source;

pub use error::{Error, Result};
pub use hot_reload::{HotReloadHandle, ReloadNotifier};
pub use model::{AppConfig, ConfigValue, ExchangeConfig, RiskConfig};
pub use source::{EnvSource, FileSource, Source};