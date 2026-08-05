//! Common exchange abstractions.
//!
//! Defines the traits that all exchange adapters implement: market data
//! streaming, REST order management, and account/position queries.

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
pub mod traits;
pub mod types;

pub use error::{ExchangeError, Result};
pub use traits::{ExchangeAdapter, MarketDataStream, RestApi};
pub use types::{
    Balance, BookLevel, Candle, CandleInterval, FundingRate, OrderBook, OrderBookSnapshot, Ticker,
    Trade,
};