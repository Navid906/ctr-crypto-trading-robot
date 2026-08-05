//! Binance adapter implementation.

use async_trait::async_trait;
use ctr_core::{Order, OrderRequest, OrderStatus, Symbol};
use ctr_exchange_common::{
    Balance, Candle, CandleInterval, FundingRate, OrderBook, OrderBookSnapshot, Ticker, Trade,
    ExchangeAdapter, MarketDataStream, RestApi, Result,
};

/// Binance exchange adapter.
pub struct BinanceAdapter {
    name: String,
    api_key: String,
    base_url: String,
    ws_url: String,
}

impl BinanceAdapter {
    #[must_use]
    pub fn new(api_key: String, api_secret: String, testnet: bool) -> Self {
        let (base_url, ws_url) = if testnet {
            ("https://testnet.binance.vision".to_string(), "wss://testnet.binance.vision/ws".to_string())
        } else {
            ("https://api.binance.com".to_string(), "wss://stream.binance.com:9443/ws".to_string())
        };
        let _ = api_secret;
        Self { name: "binance".into(), api_key, base_url, ws_url }
    }
}

#[async_trait]
impl MarketDataStream for BinanceAdapter {
    async fn subscribe_order_books(&self, _symbols: &[Symbol]) -> Result<tokio::sync::mpsc::UnboundedReceiver<OrderBook>> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = tx;
        Ok(rx)
    }
    async fn subscribe_trades(&self, _symbols: &[Symbol]) -> Result<tokio::sync::mpsc::UnboundedReceiver<Trade>> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = tx;
        Ok(rx)
    }
    async fn subscribe_tickers(&self, _symbols: &[Symbol]) -> Result<tokio::sync::mpsc::UnboundedReceiver<Ticker>> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = tx;
        Ok(rx)
    }
    fn is_connected(&self) -> bool { false }
}

#[async_trait]
impl RestApi for BinanceAdapter {
    async fn get_order_book(&self, _symbol: &Symbol, _depth: u32) -> Result<OrderBookSnapshot> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
    async fn get_recent_trades(&self, _symbol: &Symbol, _limit: u32) -> Result<Vec<Trade>> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
    async fn get_ticker(&self, _symbol: &Symbol) -> Result<Ticker> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
    async fn get_candles(&self, _symbol: &Symbol, _interval: CandleInterval, _limit: u32) -> Result<Vec<Candle>> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
    async fn get_funding_rate(&self, _symbol: &Symbol) -> Result<FundingRate> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
    async fn get_balances(&self) -> Result<Vec<Balance>> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
    async fn place_order(&self, _request: &OrderRequest) -> Result<Order> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
    async fn cancel_order(&self, _order: &Order) -> Result<OrderStatus> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
    async fn get_order_status(&self, _order: &Order) -> Result<OrderStatus> {
        Err(ctr_exchange_common::ExchangeError::Rest { status: 501, message: "not implemented".into() })
    }
}

impl ExchangeAdapter for BinanceAdapter {
    fn name(&self) -> &str { &self.name }
}

impl std::fmt::Debug for BinanceAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BinanceAdapter")
            .field("name", &self.name)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn creates_adapter() {
        let adapter = BinanceAdapter::new("key".into(), "secret".into(), true);
        assert_eq!(adapter.name(), "binance");
        assert!(!adapter.is_connected());
    }
}