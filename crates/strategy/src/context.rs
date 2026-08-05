//! Strategy execution context.

use std::sync::Arc;
use rust_decimal::Decimal;
use crate::strategy::{Signal, Strategy};

/// Shared context passed to strategies for each evaluation cycle.
#[derive(Debug, Clone)]
pub struct StrategyContext {
    pub symbols: Vec<String>,
    pub starting_equity: Decimal,
    pub risk_per_trade: Decimal,
    pub max_positions: usize,
}

impl StrategyContext {
    #[must_use]
    pub fn new(symbols: Vec<String>, starting_equity: Decimal, risk_per_trade: Decimal, max_positions: usize) -> Self {
        Self { symbols, starting_equity, risk_per_trade, max_positions }
    }
}

/// Evaluates a strategy against market data and produces signals.
pub fn evaluate(strategy: &dyn Strategy, context: &StrategyContext) -> Vec<Signal> {
    strategy.evaluate(context)
}