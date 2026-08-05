//! Trait definitions for exchange adapters.

use async_trait::async_trait;

use ctr_core::{Order, OrderRequest, OrderStatus, Symbol};

use crate::types::{Balance, Candle, CandleInterval, FundingRate, OrderBookSnapshot, Ticker, Trade};
use crate::Result;

/// A market data stream from an exchange.
#[async_trait]
pub trait MarketDataStream: Send + Sync {
    /// Subscribe to order book updates for the given symbols.
    ///
    /// Returns a stream of order book updates.
    async fn subscribe_order_books(
        &self,
        symbols: &[Symbol],
    ) -> Result<tokio::sync::mpsc::UnboundedReceiver<crate::types::OrderBook>>;

    /// Subscribe to trades for the given symbols.
    async fn subscribe_trades(
        &self,
        symbols: &[Symbol],
    ) -> Result<tokio::sync::mpsc::UnboundedReceiver<Trade>>;

    /// Subscribe to ticker updates for the given symbols.
    async fn subscribe_tickers(
        &self,
        symbols: &[Symbol],
    ) -> Result<tokio::sync::mpsc::UnboundedReceiver<Ticker>>;

    /// Check if the WebSocket connection is alive.
    fn is_connected(&self) -> bool;
}

/// The REST API for an exchange.
#[async_trait]
pub trait RestApi: Send + Sync {
    /// Fetch the current order book snapshot.
    async fn get_order_book(&self, symbol: &Symbol, depth: u32) -> Result<OrderBookSnapshot>;

    /// Fetch recent trades.
    async fn get_recent_trades(&self, symbol: &Symbol, limit: u32) -> Result<Vec<Trade>>;

    /// Fetch the current ticker.
    async fn get_ticker(&self, symbol: &Symbol) -> Result<Ticker>;

    /// Fetch historical candles.
    async fn get_candles(
        &self,
        symbol: &Symbol,
        interval: CandleInterval,
        limit: u32,
    ) -> Result<Vec<Candle>>;

    /// Fetch the current funding rate (futures).
    async fn get_funding_rate(&self, symbol: &Symbol) -> Result<FundingRate>;

    /// Fetch account balances.
    async fn get_balances(&self) -> Result<Vec<Balance>>;

    /// Submit an order to the exchange.
    async fn place_order(&self, request: &OrderRequest) -> Result<Order>;

    /// Cancel an order.
    async fn cancel_order(&self, order: &Order) -> Result<OrderStatus>;

    /// Query the current status of an order.
    async fn get_order_status(&self, order: &Order) -> Result<OrderStatus>;
}

/// A complete exchange adapter combining market data and REST.
pub trait ExchangeAdapter: MarketDataStream + RestApi {
    /// The exchange name (e.g. "binance").
    fn name(&self) -> &str;
}