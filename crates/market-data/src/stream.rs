//! Market data stream with reconnection.

use std::time::Duration;
use ctr_core::Symbol;
use crate::error::Result;

/// Configuration for the market data stream.
#[derive(Debug, Clone)]
pub struct StreamConfig {
    pub reconnect_delay: Duration,
    pub max_reconnect_attempts: u32,
    pub heartbeat_interval: Duration,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            reconnect_delay: Duration::from_secs(2),
            max_reconnect_attempts: 5,
            heartbeat_interval: Duration::from_secs(30),
        }
    }
}

/// A market data stream that manages reconnection.
pub struct MarketDataStream {
    config: StreamConfig,
    symbols: Vec<Symbol>,
    connected: std::sync::atomic::AtomicBool,
    reconnect_attempts: std::sync::atomic::AtomicU32,
}

impl MarketDataStream {
    #[must_use]
    pub fn new(config: StreamConfig, symbols: Vec<Symbol>) -> Self {
        Self {
            config,
            symbols,
            connected: std::sync::atomic::AtomicBool::new(false),
            reconnect_attempts: std::sync::atomic::AtomicU32::new(0),
        }
    }
    
    /// Mark the stream as connected.
    pub fn mark_connected(&self) {
        self.connected.store(true, std::sync::atomic::Ordering::Relaxed);
        self.reconnect_attempts.store(0, std::sync::atomic::Ordering::Relaxed);
    }
    
    /// Mark the stream as disconnected and record a reconnect attempt.
    pub fn mark_disconnected(&self) -> u32 {
        self.connected.store(false, std::sync::atomic::Ordering::Relaxed);
        let attempts = self.reconnect_attempts.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        attempts
    }
    
    /// Whether the stream is currently connected.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.connected.load(std::sync::atomic::Ordering::Relaxed)
    }
    
    /// The number of reconnect attempts.
    #[must_use]
    pub fn reconnect_attempts(&self) -> u32 {
        self.reconnect_attempts.load(std::sync::atomic::Ordering::Relaxed)
    }
    
    /// The symbols this stream subscribes to.
    #[must_use]
    pub fn symbols(&self) -> &[Symbol] { &self.symbols }
    
    /// The maximum allowed reconnect attempts.
    #[must_use]
    pub fn max_reconnect_attempts(&self) -> u32 { self.config.max_reconnect_attempts }
}

impl std::fmt::Debug for MarketDataStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MarketDataStream")
            .field("symbols", &self.symbols)
            .field("connected", &self.is_connected())
            .field("reconnect_attempts", &self.reconnect_attempts())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ctr_core::Symbol as S;
    
    #[test]
    fn tracks_connection_state() {
        let symbols = vec![S::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol"))];
        let stream = MarketDataStream::new(StreamConfig::default(), symbols);
        assert!(!stream.is_connected());
        stream.mark_connected();
        assert!(stream.is_connected());
        stream.mark_disconnected();
        assert!(!stream.is_connected());
        assert_eq!(stream.reconnect_attempts(), 1);
    }
}