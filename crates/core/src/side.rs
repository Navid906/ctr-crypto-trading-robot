//! Trade side (buy/sell) and related directional enums.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::Error;

/// The direction of an order or trade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// Buying the base asset.
    Buy,
    /// Selling the base asset.
    Sell,
}

impl Side {
    /// Return the opposite side.
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::Buy => Self::Sell,
            Self::Sell => Self::Buy,
        }
    }

    /// Signed multiplier: +1 for buy, -1 for sell.
    #[must_use]
    pub fn sign(self) -> i8 {
        match self {
            Self::Buy => 1,
            Self::Sell => -1,
        }
    }
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Buy => f.write_str("buy"),
            Self::Sell => f.write_str("sell"),
        }
    }
}

impl FromStr for Side {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "buy" | "b" | "long" => Ok(Self::Buy),
            "sell" | "s" | "short" => Ok(Self::Sell),
            other => Err(Error::Parse {
                what: "side",
                value: other.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test]
    fn opposite_works() {
        assert_eq!(Side::Buy.opposite(), Side::Sell);
        assert_eq!(Side::Sell.opposite(), Side::Buy);
    }

    #[test]
    fn sign_works() {
        assert_eq!(Side::Buy.sign(), 1);
        assert_eq!(Side::Sell.sign(), -1);
    }

    #[test_case("buy" => Side::Buy)]
    #[test_case("SELL" => Side::Sell)]
    #[test_case("B" => Side::Buy)]
    #[test_case("long" => Side::Buy)]
    #[test_case("Short" => Side::Sell)]
    fn parses_variants(input: &str) -> Side {
        input.parse().unwrap_or_else(|_| panic!("parse {input}"))
    }

    #[test]
    fn serde_round_trip_lowercase() {
        let json = serde_json::to_string(&Side::Buy).unwrap_or_else(|_| String::new());
        assert_eq!(json, "\"buy\"");
        let back: Side = serde_json::from_str(&json).unwrap_or_else(|_| Side::Sell);
        assert_eq!(back, Side::Buy);
    }
}