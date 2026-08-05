//! Typed identifiers for domain entities.
//!
//! Each identifier is a newtype over [`uuid::Uuid`] (or a validated string for
//! exchange-supplied IDs), which prevents accidentally passing one kind of ID
//! where another is expected. All formats round-trip through serde as plain
//! strings.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

use crate::{Error, Result};

macro_rules! typed_uuid_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(Uuid);

        impl $name {
            /// Generate a fresh random identifier.
            #[must_use]
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            /// The wrapped [`Uuid`].
            #[must_use]
            pub fn as_uuid(&self) -> Uuid {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl FromStr for $name {
            type Err = Error;

            fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
                let uuid = Uuid::parse_str(s).map_err(|_| Error::InvalidIdentifier(s.to_string()))?;
                Ok(Self(uuid))
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.0.to_string())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
                let raw = String::deserialize(deserializer)?;
                Self::from_str(&raw).map_err(serde::de::Error::custom)
            }
        }
    };
}

typed_uuid_id! {
    /// Unique identifier for an order within the CTR platform.
    ///
    /// This is the idempotency key: a client-generated UUID that travels with
    /// an order across reconnects and retries so the exchange cannot receive
    /// the same order twice.
    OrderId
}

typed_uuid_id! {
    /// Unique identifier for a trading account in CTR.
    AccountId
}

typed_uuid_id! {
    /// Unique identifier for a strategy instance.
    StrategyId
}

typed_uuid_id! {
    /// Unique identifier for an open position.
    PositionId
}

typed_uuid_id! {
    /// Unique identifier for a filled trade (match/execution).
    TradeId
}

/// An order identifier assigned by the exchange.
///
/// Unlike [`OrderId`], this is a validated non-empty string because exchanges
/// use arbitrary formats (numeric strings, hex, or longer generated values).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExchangeOrderId(String);

impl ExchangeOrderId {
    /// Maximum length for exchange-supplied order identifiers.
    pub const MAX_LEN: usize = 128;

    /// Validate and construct an exchange order identifier.
    ///
    /// # Errors
    /// Returns [`Error::InvalidIdentifier`] when the identifier is empty or
    /// exceeds [`Self::MAX_LEN`] characters.
    pub fn new(raw: impl Into<String>) -> Result<Self> {
        let raw = raw.into();
        if raw.is_empty() {
            return Err(Error::InvalidIdentifier("exchange order id is empty".into()));
        }
        if raw.len() > Self::MAX_LEN {
            return Err(Error::InvalidIdentifier(format!(
                "exchange order id exceeds {MAX} chars",
                MAX = Self::MAX_LEN
            )));
        }
        if raw.chars().any(|c| c.is_whitespace()) {
            return Err(Error::InvalidIdentifier(
                "exchange order id contains whitespace".into(),
            ));
        }
        Ok(Self(raw))
    }

    /// Raw string reference.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ExchangeOrderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for ExchangeOrderId {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Self::new(s.to_string())
    }
}

impl Serialize for ExchangeOrderId {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ExchangeOrderId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

/// A client-supplied order alias used to correlate orders across systems.
///
/// This is the idempotency key sent to exchanges that support a
/// `clientOrderId` field (Binance, Bybit, OKX). It is distinct from the
/// internal [`OrderId`] but must be globally unique per account.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClientOrderId(String);

impl ClientOrderId {
    /// Maximum length for client order identifiers.
    pub const MAX_LEN: usize = 64;

    /// Validate and construct a client order identifier.
    ///
    /// # Errors
    /// Returns [`Error::InvalidIdentifier`] when the identifier is empty,
    /// too long, or contains whitespace.
    pub fn new(raw: impl Into<String>) -> Result<Self> {
        let raw = raw.into();
        if raw.is_empty() {
            return Err(Error::InvalidIdentifier("client order id is empty".into()));
        }
        if raw.len() > Self::MAX_LEN {
            return Err(Error::InvalidIdentifier(format!(
                "client order id exceeds {MAX} chars",
                MAX = Self::MAX_LEN
            )));
        }
        if raw.chars().any(|c| c.is_whitespace()) {
            return Err(Error::InvalidIdentifier(
                "client order id contains whitespace".into(),
            ));
        }
        Ok(Self(raw))
    }

    /// Generate a fresh client order id from a UUID, truncated to the
    /// supported maximum length.
    #[must_use]
    pub fn generate() -> Self {
        // Uuid display is 36 chars — always within MAX_LEN.
        Self(Uuid::new_v4().to_string())
    }

    /// Raw string reference.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ClientOrderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for ClientOrderId {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Self::new(s.to_string())
    }
}

impl Serialize for ClientOrderId {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ClientOrderId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case("" => matches Err(Error::InvalidIdentifier(_)))]
    #[test_case("not-a-uuid" => matches Err(Error::InvalidIdentifier(_)))]
    #[test_case(&Uuid::new_v4().to_string() => matches Ok(_))]
    fn typed_uuid_parsing(input: &str) -> Result<OrderId> {
        input.parse()
    }

    #[test]
    fn order_id_round_trips_through_serde() {
        let id = OrderId::new();
        let json = serde_json::to_string(&id).unwrap_or_else(|_| String::new());
        let back: OrderId = serde_json::from_str(&json).unwrap_or_else(|_| OrderId::new());
        assert_eq!(id, back);
    }

    #[test_case("" => matches Err(Error::InvalidIdentifier(_)))]
    #[test_case(&"x".repeat(129) => matches Err(Error::InvalidIdentifier(_)))]
    #[test_case("has space" => matches Err(Error::InvalidIdentifier(_)))]
    #[test_case("abc123" => matches Ok(_))]
    fn exchange_order_id_validation(input: &str) -> Result<ExchangeOrderId> {
        ExchangeOrderId::new(input.to_string())
    }

    #[test]
    fn client_order_id_generate_is_valid() {
        let id = ClientOrderId::generate();
        assert!(ClientOrderId::new(id.as_str().to_string()).is_ok());
        assert!(id.as_str().len() <= ClientOrderId::MAX_LEN);
    }

    #[test]
    fn distinct_types_do_not_compare() {
        // Compile-time guarantee: OrderId vs ExchangeOrderId are different types.
        let _order: OrderId = OrderId::new();
        let _exchange: ExchangeOrderId = ExchangeOrderId::new("abc").unwrap_or_else(|_| {
            ExchangeOrderId::new("fallback").unwrap_or_else(|_| panic!("should not happen"))
        });
    }

    #[test]
    fn serde_round_trip_exchange_id() {
        let id = ExchangeOrderId::new("EX-123").unwrap_or_else(|_| {
            ExchangeOrderId::new("EX-FALLBACK").unwrap_or_else(|_| panic!("should not happen"))
        });
        let json = serde_json::to_string(&id).unwrap_or_else(|_| String::new());
        let back: ExchangeOrderId = serde_json::from_str(&json).unwrap_or_else(|_| {
            ExchangeOrderId::new("EX-FALLBACK").unwrap_or_else(|_| panic!("should not happen"))
        });
        assert_eq!(id, back);
    }
}