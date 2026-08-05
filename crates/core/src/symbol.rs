//! Market symbol type with validation.
//!
//! Symbols use a canonical normalized form: `BASE/QUOTE` (e.g. `BTC/USDT`).
//! Exchange adapters translate to/from exchange-specific formats.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// A validated market symbol.
///
/// Always stored in the canonical uppercase `BASE/QUOTE` form.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Symbol {
    base: String,
    quote: String,
    raw: String,
}

/// Maximum asset code length (e.g. `1000000CAT`).
pub const MAX_ASSET_LEN: usize = 16;

impl Symbol {
    /// Construct a symbol from base and quote asset codes.
    ///
    /// # Errors
    /// Returns [`Error::InvalidSymbol`] when either code is empty, too long,
    /// or contains characters outside `[A-Z0-9]`.
    pub fn new(base: &str, quote: &str) -> Result<Self> {
        let base = normalize_asset(base)?;
        let quote = normalize_asset(quote)?;
        let raw = format!("{base}/{quote}");
        Ok(Self { base, quote, raw })
    }

    /// Parse a symbol from its canonical `BASE/QUOTE` form.
    ///
    /// # Errors
    /// Returns [`Error::InvalidSymbol`] when the string is not `BASE/QUOTE`.
    pub fn parse(input: &str) -> Result<Self> {
        let trimmed = input.trim();
        let mut parts = trimmed.split('/');
        let base = parts.next().filter(|p| !p.is_empty());
        let quote = parts.next().filter(|p| !p.is_empty());
        let trailing = parts.next();

        match (base, quote, trailing) {
            (Some(b), Some(q), None) => Self::new(b, q),
            _ => Err(Error::InvalidSymbol(format!(
                "expected BASE/QUOTE, got '{input}'"
            ))),
        }
    }

    /// Base asset code.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Quote asset code.
    #[must_use]
    pub fn quote(&self) -> &str {
        &self.quote
    }

    /// Canonical `BASE/QUOTE` string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// `BASEQUOTE` concatenated form, as used by many exchange REST APIs.
    #[must_use]
    pub fn concat(&self) -> String {
        format!("{}{}", self.base, self.quote)
    }

    /// Lowercase concatenated form (e.g. for Binance WebSocket streams).
    #[must_use]
    pub fn concat_lower(&self) -> String {
        format!(
            "{}{}",
            self.base.to_ascii_lowercase(),
            self.quote.to_ascii_lowercase()
        )
    }
}

fn normalize_asset(input: &str) -> Result<String> {
    let asset = input.trim().to_ascii_uppercase();
    if asset.is_empty() {
        return Err(Error::InvalidSymbol("asset code is empty".into()));
    }
    if asset.len() > MAX_ASSET_LEN {
        return Err(Error::InvalidSymbol(format!(
            "asset code '{asset}' exceeds max length {MAX_ASSET_LEN}"
        )));
    }
    if !asset.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(Error::InvalidSymbol(format!(
            "asset code '{asset}' must be alphanumeric"
        )));
    }
    Ok(asset)
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw)
    }
}

impl FromStr for Symbol {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl From<Symbol> for String {
    fn from(s: Symbol) -> Self {
        s.raw
    }
}

impl TryFrom<String> for Symbol {
    type Error = Error;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalizes() {
        for (input, expected) in [
            ("btc/usdt", "BTC/USDT"),
            ("BTC/USDT", "BTC/USDT"),
            ("  eth / usdc ", "ETH/USDC"),
        ] {
            let symbol = Symbol::parse(input).unwrap_or_else(|_| panic!("parse {input}"));
            assert_eq!(symbol.as_str(), expected);
        }
    }

    #[test]
    fn rejects_invalid() {
        for input in ["", "BTC", "BTC/USDT/EXTRA", "BTC/", "BTC/US DT"] {
            let result = Symbol::parse(input);
            assert!(
                matches!(result, Err(Error::InvalidSymbol(_))),
                "expected rejection for {input:?}"
            );
        }
    }

    #[test]
    fn concat_and_lower() {
        let s = Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("valid"));
        assert_eq!(s.concat(), "BTCUSDT");
        assert_eq!(s.concat_lower(), "btcusdt");
    }

    #[test]
    fn serde_round_trip() {
        let s = Symbol::new("ETH", "USDT").unwrap_or_else(|_| panic!("valid"));
        let json = serde_json::to_string(&s).unwrap_or_else(|_| String::new());
        assert_eq!(json, "\"ETH/USDT\"");
        let back: Symbol = serde_json::from_str(&json).unwrap_or_else(|_| panic!("parse"));
        assert_eq!(back, s);
    }
}