//! Backtest results.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// A single trade from a backtest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeRecord {
    pub symbol: String,
    pub entry_price: Decimal,
    pub exit_price: Decimal,
    pub quantity: Decimal,
    pub pnl: Decimal,
    pub entry_time: ctr_core::ExchangeTimestamp,
    pub exit_time: ctr_core::ExchangeTimestamp,
}

/// The result of a backtest run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BacktestResult {
    pub starting_equity: Decimal,
    pub ending_equity: Decimal,
    pub total_pnl: Decimal,
    pub total_return_pct: f64,
    pub max_drawdown_pct: f64,
    pub sharpe_ratio: f64,
    pub win_rate: f64,
    pub total_trades: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub trades: Vec<TradeRecord>,
}

impl BacktestResult {
    #[must_use]
    pub fn new(starting_equity: Decimal) -> Self {
        Self {
            starting_equity,
            ending_equity: starting_equity,
            total_pnl: Decimal::ZERO,
            total_return_pct: 0.0,
            max_drawdown_pct: 0.0,
            sharpe_ratio: 0.0,
            win_rate: 0.0,
            total_trades: 0,
            winning_trades: 0,
            losing_trades: 0,
            trades: Vec::new(),
        }
    }
    
    /// Add a trade to the result.
    pub fn add_trade(&mut self, trade: TradeRecord) {
        self.total_pnl += trade.pnl;
        self.ending_equity = self.starting_equity + self.total_pnl;
        self.total_trades += 1;
        if trade.pnl > Decimal::ZERO {
            self.winning_trades += 1;
        } else if trade.pnl < Decimal::ZERO {
            self.losing_trades += 1;
        }
        self.trades.push(trade);
        self.win_rate = if self.total_trades > 0 {
            self.winning_trades as f64 / self.total_trades as f64
        } else { 0.0 };
        let start = self.starting_equity.to_string().parse::<f64>().unwrap_or(0.0);
        let end = self.ending_equity.to_string().parse::<f64>().unwrap_or(0.0);
        if start > 0.0 {
            self.total_return_pct = (end - start) / start * 100.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    
    #[test]
    fn tracks_trades() {
        let mut result = BacktestResult::new(dec!(10000));
        result.add_trade(TradeRecord {
            symbol: "BTC/USDT".into(),
            entry_price: dec!(50000),
            exit_price: dec!(51000),
            quantity: dec!(1),
            pnl: dec!(1000),
            entry_time: ctr_core::ExchangeTimestamp::now(),
            exit_time: ctr_core::ExchangeTimestamp::now(),
        });
        assert_eq!(result.total_trades, 1);
        assert_eq!(result.winning_trades, 1);
        assert_eq!(result.ending_equity, dec!(11000));
    }
}