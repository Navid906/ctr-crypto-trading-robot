//! Typed configuration models for CTR.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// A single configuration value that can be overridden by environment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConfigValue {
    /// A string value.
    String(String),
    /// An integer value.
    Integer(i64),
    /// A floating-point value.
    Float(f64),
    /// A boolean value.
    Bool(bool),
}

impl ConfigValue {
    /// Convert to a string, if the value is a string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    /// Convert to an integer, if the value is an integer.
    #[must_use]
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Integer(i) => Some(*i),
            _ => None,
        }
    }

    /// Convert to a float, if the value is numeric.
    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Float(f) => Some(*f),
            Self::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }

    /// Convert to a bool, if the value is a bool.
    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

/// Risk-engine configuration.
///
/// These limits are enforced by the risk engine with absolute authority.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RiskConfig {
    /// Maximum daily loss as a fraction of starting equity (e.g. 0.05 = 5%).
    pub max_daily_loss: f64,
    /// Maximum drawdown as a fraction of peak equity.
    pub max_drawdown: f64,
    /// Maximum leverage multiplier.
    pub max_leverage: f64,
    /// Maximum position size as a fraction of equity per symbol.
    pub max_position_size: f64,
    /// Maximum total exposure as a fraction of equity.
    pub max_exposure: f64,
    /// Maximum volatility (annualized) above which trading is paused.
    pub max_volatility: f64,
    /// Maximum spread (as fraction of mid) above which trading is paused.
    pub max_spread: f64,
    /// Minimum 24h volume (in quote currency) for a symbol to be tradable.
    pub min_volume_24h: f64,
    /// Maximum absolute funding rate above which trading is paused.
    pub max_funding_rate: f64,
    /// Whether news-pause mode is enabled.
    pub news_pause_enabled: bool,
    /// Whether the kill switch is armed.
    pub kill_switch_armed: bool,
}

impl Default for RiskConfig {
    fn default() -> Self {
        Self {
            max_daily_loss: 0.05,
            max_drawdown: 0.10,
            max_leverage: 3.0,
            max_position_size: 0.20,
            max_exposure: 0.50,
            max_volatility: 1.5,
            max_spread: 0.005,
            min_volume_24h: 1_000_000.0,
            max_funding_rate: 0.001,
            news_pause_enabled: true,
            kill_switch_armed: false,
        }
    }
}

impl RiskConfig {
    /// Validate the risk configuration.
    ///
    /// # Errors
    /// Returns [`Error::Validation`] when any limit is out of range.
    pub fn validate(&self) -> Result<()> {
        if !(0.0..=1.0).contains(&self.max_daily_loss) {
            return Err(Error::Validation {
                key: "risk.max_daily_loss".into(),
                message: "must be between 0 and 1".into(),
            });
        }
        if !(0.0..=1.0).contains(&self.max_drawdown) {
            return Err(Error::Validation {
                key: "risk.max_drawdown".into(),
                message: "must be between 0 and 1".into(),
            });
        }
        if self.max_leverage <= 0.0 {
            return Err(Error::Validation {
                key: "risk.max_leverage".into(),
                message: "must be positive".into(),
            });
        }
        if !(0.0..=1.0).contains(&self.max_position_size) {
            return Err(Error::Validation {
                key: "risk.max_position_size".into(),
                message: "must be between 0 and 1".into(),
            });
        }
        if !(0.0..=1.0).contains(&self.max_exposure) {
            return Err(Error::Validation {
                key: "risk.max_exposure".into(),
                message: "must be between 0 and 1".into(),
            });
        }
        Ok(())
    }
}

/// Configuration for a single exchange connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExchangeConfig {
    /// The exchange name (e.g. "binance", "bybit", "okx").
    pub name: String,
    /// Whether this exchange is enabled.
    pub enabled: bool,
    /// The base REST API URL.
    pub rest_url: String,
    /// The base WebSocket URL.
    pub ws_url: String,
    /// Whether to use the testnet/sandbox environment.
    pub testnet: bool,
    /// The API key (usually from environment).
    pub api_key: String,
    /// The API secret (usually from environment).
    pub api_secret: String,
    /// The API passphrase (OKX only).
    pub api_passphrase: String,
    /// Symbols to subscribe to.
    pub symbols: Vec<String>,
}

impl Default for ExchangeConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            enabled: false,
            rest_url: String::new(),
            ws_url: String::new(),
            testnet: false,
            api_key: String::new(),
            api_secret: String::new(),
            api_passphrase: String::new(),
            symbols: Vec::new(),
        }
    }
}

/// The top-level application configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// The application name.
    pub app_name: String,
    /// The environment (dev, test, staging, prod).
    pub environment: String,
    /// The log level.
    pub log_level: String,
    /// The risk configuration.
    pub risk: RiskConfig,
    /// Exchange configurations keyed by exchange name.
    pub exchanges: HashMap<String, ExchangeConfig>,
    /// The database connection string.
    pub database_url: String,
    /// The Redis connection string.
    pub redis_url: String,
    /// The NATS connection string.
    pub nats_url: String,
    /// The dashboard API bind address.
    pub dashboard_bind: String,
    /// Arbitrary extra configuration values.
    pub extra: HashMap<String, ConfigValue>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app_name: "ctr".into(),
            environment: "dev".into(),
            log_level: "info".into(),
            risk: RiskConfig::default(),
            exchanges: HashMap::new(),
            database_url: "postgres://localhost/ctr".into(),
            redis_url: "redis://localhost:6379".into(),
            nats_url: "nats://localhost:4222".into(),
            dashboard_bind: "127.0.0.1:8080".into(),
            extra: HashMap::new(),
        }
    }
}

impl AppConfig {
    /// Validate the full configuration.
    ///
    /// # Errors
    /// Returns [`Error::Validation`] when any part of the config is invalid.
    pub fn validate(&self) -> Result<()> {
        if self.app_name.is_empty() {
            return Err(Error::Validation {
                key: "app_name".into(),
                message: "must not be empty".into(),
            });
        }
        self.risk.validate()?;
        for (name, exchange) in &self.exchanges {
            if exchange.name.is_empty() {
                return Err(Error::Validation {
                    key: format!("exchanges.{name}.name"),
                    message: "must not be empty".into(),
                });
            }
            if exchange.enabled && exchange.rest_url.is_empty() {
                return Err(Error::Validation {
                    key: format!("exchanges.{name}.rest_url"),
                    message: "must not be empty when enabled".into(),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_defaults_are_valid() {
        let risk = RiskConfig::default();
        assert!(risk.validate().is_ok());
    }

    #[test]
    fn risk_rejects_invalid_daily_loss() {
        let mut risk = RiskConfig::default();
        risk.max_daily_loss = 1.5;
        assert!(matches!(
            risk.validate(),
            Err(Error::Validation { key, .. }) if key == "risk.max_daily_loss"
        ));
    }

    #[test]
    fn config_value_variants() {
        assert_eq!(ConfigValue::String("x".into()).as_str(), Some("x"));
        assert_eq!(ConfigValue::Integer(5).as_i64(), Some(5));
        assert_eq!(ConfigValue::Integer(5).as_f64(), Some(5.0));
        assert_eq!(ConfigValue::Bool(true).as_bool(), Some(true));
        assert_eq!(ConfigValue::String("x".into()).as_i64(), None);
    }

    #[test]
    fn app_config_defaults_validate() {
        let config = AppConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn app_config_rejects_empty_name() {
        let mut config = AppConfig::default();
        config.app_name = String::new();
        assert!(matches!(
            config.validate(),
            Err(Error::Validation { key, .. }) if key == "app_name"
        ));
    }
}