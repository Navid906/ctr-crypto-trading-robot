//! Position types.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ctr_core::{ExchangeTimestamp, PositionId, Symbol};

/// The side of a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PositionSide {
    Long,
    Short,
}

/// An open position.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub position_id: PositionId,
    pub symbol: Symbol,
    pub side: PositionSide,
    pub quantity: Decimal,
    pub entry_price: Decimal,
    pub unrealized_pnl: Decimal,
    pub realized_pnl: Decimal,
    pub opened_at: ExchangeTimestamp,
    pub updated_at: ExchangeTimestamp,
}

impl Position {
    #[must_use]
    pub fn new(symbol: Symbol, side: PositionSide, quantity: Decimal, entry_price: Decimal) -> Self {
        let now = ExchangeTimestamp::now();
        Self {
            position_id: PositionId::new(),
            symbol,
            side,
            quantity,
            entry_price,
            unrealized_pnl: Decimal::ZERO,
            realized_pnl: Decimal::ZERO,
            opened_at: now,
            updated_at: now,
        }
    }
    
    /// Update unrealized P&L given the current mark price.
    pub fn mark(&mut self, mark_price: Decimal) {
        let diff = match self.side {
            PositionSide::Long => mark_price - self.entry_price,
            PositionSide::Short => self.entry_price - mark_price,
        };
        self.unrealized_pnl = diff * self.quantity;
        self.updated_at = ExchangeTimestamp::now();
    }
    
    /// Whether the position is flat (zero quantity).
    #[must_use]
    pub fn is_flat(&self) -> bool { self.quantity == Decimal::ZERO }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    
    #[test]
    fn long_position_marks_correctly() {
        let mut pos = Position::new(
            ctr_core::Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol")),
            PositionSide::Long,
            dec!(1),
            dec!(50000),
        );
        pos.mark(dec!(51000));
        assert_eq!(pos.unrealized_pnl, dec!(1000));
    }
    
    #[test]
    fn short_position_marks_correctly() {
        let mut pos = Position::new(
            ctr_core::Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol")),
            PositionSide::Short,
            dec!(1),
            dec!(50000),
        );
        pos.mark(dec!(49000));
        assert_eq!(pos.unrealized_pnl, dec!(1000));
    }
}