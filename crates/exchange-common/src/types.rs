//! Market data types shared across all exchange adapters.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use ctr_core::{ExchangeTimestamp, Side, Symbol};

/// A single level in the order book.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookLevel {
    /// The price level.
    pub price: Decimal,
    /// The quantity available at this price.
    pub quantity: Decimal,
}

/// An order book snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    /// The symbol.
    pub symbol: Symbol,
    /// The timestamp of the snapshot.
    pub timestamp: ExchangeTimestamp,
    /// Sorted bids (highest first).
    pub bids: Vec<BookLevel>,
    /// Sorted asks (lowest first).
    pub asks: Vec<BookLevel>,
}

/// An incremental order book update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderBook {
    /// The symbol.
    pub symbol: Symbol,
    /// The timestamp.
    pub timestamp: ExchangeTimestamp,
    /// The sequence number for gap detection.
    pub sequence: u64,
    /// Updated bid levels.
    pub bids: Vec<BookLevel>,
    /// Updated ask levels.
    pub asks: Vec<BookLevel>,
}

/// A trade (execution) from the exchange.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trade {
    /// The symbol.
    pub symbol: Symbol,
    /// The trade id (exchange-assigned).
    pub trade_id: String,
    /// The trade price.
    pub price: Decimal,
    /// The trade quantity.
    pub quantity: Decimal,
    /// The side (taker side).
    pub side: Side,
    /// The timestamp.
    pub timestamp: ExchangeTimestamp,
}

/// A ticker (24h statistics).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ticker {
    /// The symbol.
    pub symbol: Symbol,
    /// The last price.
    pub last_price: Decimal,
    /// The best bid price.
    pub best_bid: Decimal,
    /// The best ask price.
    pub best_ask: Decimal,
    /// The 24h volume in base currency.
    pub volume_24h: Decimal,
    /// The 24h volume in quote currency.
    pub quote_volume_24h: Decimal,
    /// The 24h high.
    pub high_24h: Decimal,
    /// The 24h low.
    pub low_24h: Decimal,
    /// The timestamp.
    pub timestamp: ExchangeTimestamp,
}

/// Candlestick interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CandleInterval {
    /// 1 minute.
    M1,
    /// 5 minutes.
    M5,
    /// 15 minutes.
    M15,
    /// 1 hour.
    H1,
    /// 4 hours.
    H4,
    /// 1 day.
    D1,
}

impl CandleInterval {
    /// The interval duration in seconds.
    #[must_use]
    pub const fn as_seconds(self) -> i64 {
        match self {
            Self::M1 => 60,
            Self::M5 => 300,
            Self::M15 => 900,
            Self::H1 => 3_600,
            Self::H4 => 14_400,
            Self::D1 => 86_400,
        }
    }
}

/// A candlestick (OHLCV).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Candle {
    /// The symbol.
    pub symbol: Symbol,
    /// The interval.
    pub interval: CandleInterval,
    /// The open time.
    pub open_time: ExchangeTimestamp,
    /// The close time.
    pub close_time: ExchangeTimestamp,
    /// Open price.
    pub open: Decimal,
    /// High price.
    pub high: Decimal,
    /// Low price.
    pub low: Decimal,
    /// Close price.
    pub close: Decimal,
    /// Volume in base currency.
    pub volume: Decimal,
    /// Volume in quote currency.
    pub quote_volume: Decimal,
}

/// A funding rate update (futures).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FundingRate {
    /// The symbol.
    pub symbol: Symbol,
    /// The funding rate.
    pub rate: Decimal,
    /// The next funding time.
    pub next_funding_time: ExchangeTimestamp,
    /// The timestamp.
    pub timestamp: ExchangeTimestamp,
}

/// An account balance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Balance {
    /// The asset code (e.g. "USDT").
    pub asset: String,
    /// The total balance.
    pub total: Decimal,
    /// The available balance.
    pub available: Decimal,
    /// The locked/pending balance.
    pub locked: Decimal,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candle_interval_seconds() {
        assert_eq!(CandleInterval::M1.as_seconds(), 60);
        assert_eq!(CandleInterval::H1.as_seconds(), 3_600);
        assert_eq!(CandleInterval::D1.as_seconds(), 86_400);
    }

    #[test]
    fn book_level_serializes() {
        let level = BookLevel {
            price: Decimal::new(50000, 0),
            quantity: Decimal::new(5, 1),
        };
        let json = serde_json::to_string(&level).unwrap_or_else(|_| String::new());
        assert!(json.contains("50000"));
    }
}