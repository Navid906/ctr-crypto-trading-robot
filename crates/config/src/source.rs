//! Configuration sources: file loading and environment overrides.

use std::collections::HashMap;
use std::env;
use std::path::Path;

use crate::model::{AppConfig, ConfigValue};
use crate::{Error, Result};

/// A source of configuration values.
pub trait Source {
    /// Load the configuration from this source.
    ///
    /// # Errors
    /// Returns an error when the source cannot be read or parsed.
    fn load(&self) -> Result<AppConfig>;
}

/// Loads configuration from a TOML file.
#[derive(Debug, Clone)]
pub struct FileSource {
    path: String,
}

impl FileSource {
    /// Create a new file source for the given path.
    #[must_use]
    pub fn new(path: impl Into<String>) -> Self {
        Self { path: path.into() }
    }
}

impl Source for FileSource {
    fn load(&self) -> Result<AppConfig> {
        let raw = std::fs::read_to_string(&self.path).map_err(|e| Error::Io {
            path: self.path.clone(),
            message: e.to_string(),
        })?;
        let config: AppConfig = toml::from_str(&raw).map_err(|e| Error::Parse {
            path: self.path.clone(),
            message: e.to_string(),
        })?;
        config.validate()?;
        Ok(config)
    }
}

/// Applies environment-variable overrides to a configuration.
///
/// Overrides use the `ctr__<KEY>` convention where `<KEY>` is the
/// dot-separated config path with dots replaced by double underscores.
/// For example, `ctr__RISK__MAX_DAILY_LOSS=0.02` overrides
/// `risk.max_daily_loss`.
#[derive(Debug, Clone, Default)]
pub struct EnvSource {
    prefix: String,
}

impl EnvSource {
    /// Create a new environment source with the default `ctr__` prefix.
    #[must_use]
    pub fn new() -> Self {
        Self {
            prefix: "ctr__".to_string(),
        }
    }

    /// Create a new environment source with a custom prefix.
    #[must_use]
    pub fn with_prefix(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }

    /// Apply environment overrides to a configuration.
    ///
    /// # Errors
    /// Returns [`Error::EnvOverride`] when an override cannot be applied.
    pub fn apply(&self, config: &mut AppConfig) -> Result<()> {
        let overrides = self.collect_overrides()?;
        for (key, value) in overrides {
            self.apply_override(config, &key, &value)?;
        }
        Ok(())
    }

    fn collect_overrides(&self) -> Result<HashMap<String, String>> {
        let mut result = HashMap::new();
        for (var, value) in env::vars() {
            if let Some(key) = var.strip_prefix(&self.prefix) {
                let key = key.replace("__", ".");
                result.insert(key.to_ascii_lowercase(), value);
            }
        }
        Ok(result)
    }

    fn apply_override(&self, config: &mut AppConfig, key: &str, value: &str) -> Result<()> {
        match key {
            "app_name" => config.app_name = value.to_string(),
            "environment" => config.environment = value.to_string(),
            "log_level" => config.log_level = value.to_string(),
            "database_url" => config.database_url = value.to_string(),
            "redis_url" => config.redis_url = value.to_string(),
            "nats_url" => config.nats_url = value.to_string(),
            "dashboard_bind" => config.dashboard_bind = value.to_string(),
            "risk.max_daily_loss" => config.risk.max_daily_loss = parse_float(key, value)?,
            "risk.max_drawdown" => config.risk.max_drawdown = parse_float(key, value)?,
            "risk.max_leverage" => config.risk.max_leverage = parse_float(key, value)?,
            "risk.max_position_size" => config.risk.max_position_size = parse_float(key, value)?,
            "risk.max_exposure" => config.risk.max_exposure = parse_float(key, value)?,
            "risk.max_volatility" => config.risk.max_volatility = parse_float(key, value)?,
            "risk.max_spread" => config.risk.max_spread = parse_float(key, value)?,
            "risk.min_volume_24h" => config.risk.min_volume_24h = parse_float(key, value)?,
            "risk.max_funding_rate" => config.risk.max_funding_rate = parse_float(key, value)?,
            "risk.news_pause_enabled" => config.risk.news_pause_enabled = parse_bool(key, value)?,
            "risk.kill_switch_armed" => config.risk.kill_switch_armed = parse_bool(key, value)?,
            _ => {
                // Unknown keys are stored in extra for forward compatibility.
                config.extra.insert(key.to_string(), ConfigValue::String(value.to_string()));
            }
        }
        Ok(())
    }
}

fn parse_float(key: &str, value: &str) -> Result<f64> {
    value.parse::<f64>().map_err(|_| Error::EnvOverride {
        raw: value.to_string(),
        message: format!("expected a number for {key}"),
    })
}

fn parse_bool(key: &str, value: &str) -> Result<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(Error::EnvOverride {
            raw: value.to_string(),
            message: format!("expected a boolean for {key}"),
        }),
    }
}

/// Load a configuration from a file and apply environment overrides.
///
/// # Errors
/// Returns an error when the file cannot be read, parsed, or validated.
pub fn load_config(path: impl AsRef<Path>) -> Result<AppConfig> {
    let file_source = FileSource::new(path.as_ref().to_string_lossy().to_string());
    let mut config = file_source.load()?;
    let env_source = EnvSource::new();
    env_source.apply(&mut config)?;
    config.validate()?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ConfigValue;

    #[test]
    fn file_source_loads_valid_toml() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
app_name = "test-app"
environment = "test"
log_level = "debug"
[risk]
max_daily_loss = 0.02
"#,
        )
        .unwrap_or_else(|_| panic!("write"));
        let source = FileSource::new(path.to_string_lossy().to_string());
        let config = source.load().unwrap_or_else(|_| panic!("load"));
        assert_eq!(config.app_name, "test-app");
        assert_eq!(config.risk.max_daily_loss, 0.02);
    }

    #[test]
    fn file_source_rejects_invalid_toml() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "not [valid toml").unwrap_or_else(|_| panic!("write"));
        let source = FileSource::new(path.to_string_lossy().to_string());
        assert!(matches!(source.load(), Err(Error::Parse { .. })));
    }

    #[test]
    fn env_override_applies_known_keys() {
        let mut config = AppConfig::default();
        let source = EnvSource::with_prefix("TEST__");
        // Simulate by directly calling apply_override.
        source
            .apply_override(&mut config, "risk.max_daily_loss", "0.01")
            .unwrap_or_else(|_| panic!("apply"));
        assert_eq!(config.risk.max_daily_loss, 0.01);
    }

    #[test]
    fn env_override_unknown_key_goes_to_extra() {
        let mut config = AppConfig::default();
        let source = EnvSource::with_prefix("TEST__");
        source
            .apply_override(&mut config, "custom.feature", "enabled")
            .unwrap_or_else(|_| panic!("apply"));
        assert_eq!(
            config.extra.get("custom.feature"),
            Some(&ConfigValue::String("enabled".into()))
        );
    }

    #[test]
    fn parse_bool_accepts_variants() {
        assert!(parse_bool("k", "true").unwrap_or_else(|_| panic!("parse")));
        assert!(parse_bool("k", "1").unwrap_or_else(|_| panic!("parse")));
        assert!(!parse_bool("k", "false").unwrap_or_else(|_| panic!("parse")));
        assert!(matches!(parse_bool("k", "maybe"), Err(Error::EnvOverride { .. })));
    }
}