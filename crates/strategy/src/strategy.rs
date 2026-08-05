//! Strategy types and the Strategy trait.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use crate::context::StrategyContext;

/// The type of a strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrategyType {
    Grid,
    Dca,
    Momentum,
    MeanReversion,
    Arbitrage,
    Custom,
}

/// Configuration shared by all strategies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrategyConfig {
    pub name: String,
    pub strategy_type: StrategyType,
    pub symbols: Vec<String>,
    pub max_positions: usize,
    pub risk_per_trade: Decimal,
    pub enabled: bool,
}

/// A trading signal produced by a strategy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signal {
    pub symbol: String,
    pub side: SignalSide,
    pub confidence: f64,
    pub reason: String,
    pub timestamp: ctr_core::ExchangeTimestamp,
}

/// The side of a signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SignalSide {
    Buy,
    Sell,
    Hold,
}

impl Default for Signal {
    fn default() -> Self {
        Self {
            symbol: String::new(),
            side: SignalSide::Hold,
            confidence: 0.0,
            reason: String::new(),
            timestamp: ctr_core::ExchangeTimestamp::now(),
        }
    }
}

/// The Strategy trait — implemented by all trading strategies.
pub trait Strategy: Send + Sync {
    /// The strategy name.
    fn name(&self) -> &str;
    /// Evaluate the current market state and produce signals.
    fn evaluate(&self, context: &StrategyContext) -> Vec<Signal>;
    /// The strategy type.
    fn strategy_type(&self) -> StrategyType;
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    
    struct DummyStrategy;
    
    impl Strategy for DummyStrategy {
        fn name(&self) -> &str { "dummy" }
        fn evaluate(&self, _ctx: &StrategyContext) -> Vec<Signal> {
            vec![Signal {
                symbol: "BTC/USDT".into(),
                side: SignalSide::Buy,
                confidence: 0.8,
                reason: "test".into(),
                timestamp: ctr_core::ExchangeTimestamp::now(),
            }]
        }
        fn strategy_type(&self) -> StrategyType { StrategyType::Momentum }
    }
    
    #[test]
    fn signal_defaults() {
        let s = Signal::default();
        assert_eq!(s.side, SignalSide::Hold);
        assert_eq!(s.confidence, 0.0);
    }
    
    #[test]
    fn strategy_evaluates() {
        let strat = DummyStrategy;
        let ctx = StrategyContext::new(
            vec!["BTC/USDT".into()],
            dec!(100000),
            dec!(0.01),
            3,
        );
        let signals = strat.evaluate(&ctx);
        assert_eq!(signals.len(), 1);
        assert_eq!(signals[0].side, SignalSide::Buy);
    }
}