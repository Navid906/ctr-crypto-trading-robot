//! The risk engine — the single gatekeeper for all trading.

use std::sync::Arc;

use parking_lot::RwLock;
use tracing::warn;

use ctr_core::OrderRequest;

use crate::error::{RiskError, Result};
use crate::rules::{RiskCheck, RiskVerdict};
use crate::state::{RiskSnapshot, RiskState};

/// The risk engine.
///
/// This is the **only** component that can approve an order. All order
/// requests — including those from the AI — must pass through
/// [RiskEngine::approve]. The risk engine is constructed with a set of
/// rules that are evaluated in order; the first rejection wins.
pub struct RiskEngine {
    state: Arc<RwLock<RiskState>>,
    rules: Vec<Box<dyn RiskCheck>>,
}

impl RiskEngine {
    /// Create a new risk engine with the given rules.
    #[must_use]
    pub fn new(state: Arc<RwLock<RiskState>>, rules: Vec<Box<dyn RiskCheck>>) -> Self {
        Self { state, rules }
    }

    /// Approve or reject an order request.
    ///
    /// This is the single entry point through which all orders must pass.
    /// The AI **cannot** bypass this — the execution engine calls this
    /// method before submitting any order to an exchange.
    ///
    /// # Errors
    /// Returns [RiskError] when the order is rejected.
    pub fn approve(&self, request: &OrderRequest) -> Result<()> {
        let state_guard = self.state.read();
        if state_guard.kill_switch {
            warn!("order rejected: kill switch active");
            return Err(RiskError::KillSwitchActive);
        }
        if state_guard.news_pause {
            warn!("order rejected: news pause active");
            return Err(RiskError::NewsPauseActive);
        }
        if state_guard.emergency_flatten {
            warn!("order rejected: emergency flatten active");
            return Err(RiskError::EmergencyFlattenActive);
        }
        let snapshot = state_guard.snapshot();
        drop(state_guard);

        for rule in &self.rules {
            match rule.check(request, &snapshot) {
                RiskVerdict::Approve => {}
                RiskVerdict::Reject { rule, reason } => {
                    warn!(rule = %rule, reason = %reason, "order rejected by risk engine");
                    return Err(RiskError::Rejected { rule, reason });
                }
            }
        }
        Ok(())
    }

    /// Get a snapshot of the current risk state.
    #[must_use]
    pub fn snapshot(&self) -> RiskSnapshot {
        self.state.read().snapshot()
    }

    /// Arm the kill switch.
    pub fn arm_kill_switch(&self) {
        self.state.write().arm_kill_switch();
    }

    /// Trigger emergency flatten.
    pub fn emergency_flatten(&self) {
        self.state.write().trigger_emergency_flatten();
    }
}

impl std::fmt::Debug for RiskEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RiskEngine")
            .field("rule_count", &self.rules.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{KillSwitch, MaxDailyLoss, MaxPositionSize};
    use ctr_core::{AccountId, ClientOrderId, OrderType, Side, StrategyId, Symbol};
    use rust_decimal_macros::dec;

    fn make_engine(equity: f64) -> RiskEngine {
        let state = Arc::new(RwLock::new(RiskState::new(equity)));
        let rules: Vec<Box<dyn RiskCheck>> = vec![
            Box::new(KillSwitch { armed: false }),
            Box::new(MaxDailyLoss { max_loss: 0.05 }),
            Box::new(MaxPositionSize { max_fraction: 0.20 }),
        ];
        RiskEngine::new(state, rules)
    }

    fn order() -> OrderRequest {
        OrderRequest::builder()
            .account_id(AccountId::new())
            .strategy_id(StrategyId::new())
            .symbol(Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol")))
            .side(Side::Buy)
            .order_type(OrderType::Limit)
            .quantity(dec!(0.1))
            .price(dec!(50000))
            .client_order_id(ClientOrderId::generate())
            .build()
            .unwrap_or_else(|_| panic!("order"))
    }

    #[test]
    fn approves_valid_order() {
        let engine = make_engine(100000.0);
        assert!(engine.approve(&order()).is_ok());
    }

    #[test]
    fn rejects_when_kill_switch_armed() {
        let engine = make_engine(100000.0);
        engine.arm_kill_switch();
        assert!(matches!(engine.approve(&order()), Err(RiskError::KillSwitchActive)));
    }

    #[test]
    fn rejects_oversized_position() {
        let engine = make_engine(1000.0);
        // 0.1 BTC * 50000 = 5000 notional, equity 1000 => 500% >> 20%
        assert!(matches!(engine.approve(&order()), Err(RiskError::Rejected { .. })));
    }
}