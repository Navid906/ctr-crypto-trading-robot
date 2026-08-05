//! Portfolio — tracks all positions and equity.

use std::collections::HashMap;
use parking_lot::RwLock;
use rust_decimal::Decimal;
use ctr_core::Symbol;
use crate::position::{Position, PositionSide};

/// The portfolio manager.
pub struct Portfolio {
    positions: RwLock<HashMap<String, Position>>,
    starting_equity: Decimal,
}

impl Portfolio {
    #[must_use]
    pub fn new(starting_equity: Decimal) -> Self {
        Self { positions: RwLock::new(HashMap::new()), starting_equity }
    }
    
    /// Get all open positions.
    pub fn positions(&self) -> Vec<Position> {
        self.positions.read().values().cloned().collect()
    }
    
    /// Get a position by symbol.
    #[must_use]
    pub fn get_position(&self, symbol: &Symbol) -> Option<Position> {
        self.positions.read().get(symbol.as_str()).cloned()
    }
    
    /// Open or add to a position.
    pub fn add_position(&self, symbol: Symbol, side: PositionSide, qty: Decimal, price: Decimal) {
        let mut positions = self.positions.write();
        let key = symbol.as_str().to_string();
        positions.entry(key).and_modify(|p| {
            p.quantity += qty;
            p.updated_at = ctr_core::ExchangeTimestamp::now();
        }).or_insert_with(|| Position::new(symbol, side, qty, price));
    }
    
    /// Close or reduce a position.
    pub fn reduce_position(&self, symbol: &Symbol, qty: Decimal) {
        let mut positions = self.positions.write();
        if let Some(pos) = positions.get_mut(symbol.as_str()) {
            pos.quantity -= qty;
            if pos.quantity <= Decimal::ZERO {
                positions.remove(symbol.as_str());
            }
        }
    }
    
    /// Mark all positions to market.
    pub fn mark_all(&self, prices: &HashMap<String, Decimal>) {
        let mut positions = self.positions.write();
        for (key, pos) in positions.iter_mut() {
            if let Some(price) = prices.get(key) {
                pos.mark(*price);
            }
        }
    }
    
    /// Total unrealized P&L across all positions.
    pub fn total_unrealized_pnl(&self) -> Decimal {
        self.positions.read().values().map(|p| p.unrealized_pnl).sum()
    }
    
    /// Starting equity.
    #[must_use]
    pub fn starting_equity(&self) -> Decimal { self.starting_equity }
    
    /// Current equity (starting + unrealized P&L).
    pub fn current_equity(&self) -> Decimal {
        self.starting_equity + self.total_unrealized_pnl()
    }
    
    /// Total open exposure (notional).
    pub fn total_exposure(&self) -> Decimal {
        self.positions.read().values()
            .map(|p| p.quantity * p.entry_price)
            .sum()
    }
    
    /// Number of open positions.
    pub fn position_count(&self) -> usize {
        self.positions.read().len()
    }
}

impl std::fmt::Debug for Portfolio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Portfolio")
            .field("positions", &self.positions.read().len())
            .field("starting_equity", &self.starting_equity)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    
    #[test]
    fn tracks_positions() {
        let portfolio = Portfolio::new(dec!(100000));
        let symbol = Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol"));
        portfolio.add_position(symbol.clone(), PositionSide::Long, dec!(1), dec!(50000));
        assert_eq!(portfolio.position_count(), 1);
        assert_eq!(portfolio.total_exposure(), dec!(50000));
    }
    
    #[test]
    fn marks_to_market() {
        let portfolio = Portfolio::new(dec!(100000));
        let symbol = Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol"));
        portfolio.add_position(symbol.clone(), PositionSide::Long, dec!(1), dec!(50000));
        let mut prices = HashMap::new();
        prices.insert("BTC/USDT".to_string(), dec!(51000));
        portfolio.mark_all(&prices);
        assert_eq!(portfolio.total_unrealized_pnl(), dec!(1000));
        assert_eq!(portfolio.current_equity(), dec!(101000));
    }
    
    #[test]
    fn reduces_positions() {
        let portfolio = Portfolio::new(dec!(100000));
        let symbol = Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol"));
        portfolio.add_position(symbol.clone(), PositionSide::Long, dec!(1), dec!(50000));
        portfolio.reduce_position(&symbol, dec!(0.5));
        assert_eq!(portfolio.position_count(), 1);
        portfolio.reduce_position(&symbol, dec!(0.5));
        assert_eq!(portfolio.position_count(), 0);
    }
}