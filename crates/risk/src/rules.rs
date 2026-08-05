//! Risk rules and verdicts.

use ctr_core::OrderRequest;
use rust_decimal::Decimal;

use crate::state::RiskSnapshot;

/// The verdict from a risk check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiskVerdict {
    /// The order is approved.
    Approve,
    /// The order is rejected.
    Reject {
        /// The rule that rejected it.
        rule: String,
        /// The reason.
        reason: String,
    },
}

impl RiskVerdict {
    /// Whether the verdict is an approval.
    #[must_use]
    pub fn is_approve(&self) -> bool {
        matches!(self, Self::Approve)
    }
}

/// A single risk check.
pub trait RiskCheck: Send + Sync {
    /// The name of this check.
    fn name(&self) -> &'static str;
    /// Evaluate this check against the order and current state.
    fn check(&self, request: &OrderRequest, state: &RiskSnapshot) -> RiskVerdict;
}

/// The maximum daily loss rule.
pub struct MaxDailyLoss {
    /// The maximum daily loss as a fraction of starting equity.
    pub max_loss: f64,
}

impl RiskCheck for MaxDailyLoss {
    fn name(&self) -> &'static str { "max_daily_loss" }
    fn check(&self, _request: &OrderRequest, state: &RiskSnapshot) -> RiskVerdict {
        if state.daily_pnl < 0.0 {
            let loss_fraction = (-state.daily_pnl) / state.starting_equity.max(1.0);
            if loss_fraction >= self.max_loss {
                return RiskVerdict::Reject {
                    rule: self.name().into(),
                    reason: format!("daily loss {loss_fraction:.4} >= max {max:.4}", max = self.max_loss),
                };
            }
        }
        RiskVerdict::Approve
    }
}

/// The maximum drawdown rule.
pub struct MaxDrawdown {
    /// The maximum drawdown as a fraction of peak equity.
    pub max_drawdown: f64,
}

impl RiskCheck for MaxDrawdown {
    fn name(&self) -> &'static str { "max_drawdown" }
    fn check(&self, _request: &OrderRequest, state: &RiskSnapshot) -> RiskVerdict {
        if state.peak_equity > 0.0 {
            let drawdown = (state.peak_equity - state.current_equity) / state.peak_equity;
            if drawdown >= self.max_drawdown {
                return RiskVerdict::Reject {
                    rule: self.name().into(),
                    reason: format!("drawdown {drawdown:.4} >= max {max:.4}", max = self.max_drawdown),
                };
            }
        }
        RiskVerdict::Approve
    }
}

/// The maximum position size rule.
pub struct MaxPositionSize {
    /// The maximum position size as a fraction of equity.
    pub max_fraction: f64,
}

impl RiskCheck for MaxPositionSize {
    fn name(&self) -> &'static str { "max_position_size" }
    fn check(&self, request: &OrderRequest, state: &RiskSnapshot) -> RiskVerdict {
        let notional = request.quantity * request.price.unwrap_or(Decimal::ZERO);
        let notional_f64 = notional.to_string().parse::<f64>().unwrap_or(0.0);
        let fraction = notional_f64 / state.current_equity.max(1.0);
        if fraction > self.max_fraction {
            return RiskVerdict::Reject {
                rule: self.name().into(),
                reason: format!("position fraction {fraction:.4} > max {max:.4}", max = self.max_fraction),
            };
        }
        RiskVerdict::Approve
    }
}

/// The kill switch rule.
pub struct KillSwitch {
    /// Whether the kill switch is armed.
    pub armed: bool,
}

impl RiskCheck for KillSwitch {
    fn name(&self) -> &'static str { "kill_switch" }
    fn check(&self, _request: &OrderRequest, _state: &RiskSnapshot) -> RiskVerdict {
        if self.armed {
            RiskVerdict::Reject {
                rule: self.name().into(),
                reason: "kill switch is active".into(),
            }
        } else {
            RiskVerdict::Approve
        }
    }
}

/// The news pause rule.
pub struct NewsPause {
    /// Whether news pause is active.
    pub active: bool,
}

impl RiskCheck for NewsPause {
    fn name(&self) -> &'static str { "news_pause" }
    fn check(&self, _request: &OrderRequest, _state: &RiskSnapshot) -> RiskVerdict {
        if self.active {
            RiskVerdict::Reject {
                rule: self.name().into(),
                reason: "news pause mode is active".into(),
            }
        } else {
            RiskVerdict::Approve
        }
    }
}

/// A type alias for a boxed risk check.
pub type RiskRule = Box<dyn RiskCheck>;

#[cfg(test)]
mod tests {
    use super::*;
    use ctr_core::{AccountId, ClientOrderId, OrderType, Side, StrategyId, Symbol};
    use rust_decimal_macros::dec;

    fn snapshot(equity: f64) -> RiskSnapshot {
        RiskSnapshot {
            current_equity: equity,
            starting_equity: equity,
            peak_equity: equity,
            daily_pnl: 0.0,
            open_exposure: 0.0,
            spread: 0.0,
            volatility: 0.0,
            funding_rate: 0.0,
            volume_24h: 0.0,
        }
    }

    fn order(qty: Decimal, price: Decimal) -> OrderRequest {
        OrderRequest::builder()
            .account_id(AccountId::new())
            .strategy_id(StrategyId::new())
            .symbol(Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol")))
            .side(Side::Buy)
            .order_type(OrderType::Limit)
            .quantity(qty)
            .price(price)
            .client_order_id(ClientOrderId::generate())
            .build()
            .unwrap_or_else(|_| panic!("order"))
    }

    #[test]
    fn max_daily_loss_rejects() {
        let rule = MaxDailyLoss { max_loss: 0.05 };
        let mut state = snapshot(10000.0);
        state.daily_pnl = -600.0; // 6% loss
        let req = order(dec!(1), dec!(50000));
        assert!(!rule.check(&req, &state).is_approve());
    }

    #[test]
    fn max_daily_loss_approves() {
        let rule = MaxDailyLoss { max_loss: 0.05 };
        let state = snapshot(10000.0);
        let req = order(dec!(1), dec!(50000));
        assert!(rule.check(&req, &state).is_approve());
    }

    #[test]
    fn kill_switch_rejects_when_armed() {
        let rule = KillSwitch { armed: true };
        let state = snapshot(10000.0);
        let req = order(dec!(1), dec!(50000));
        assert!(!rule.check(&req, &state).is_approve());
    }

    #[test]
    fn position_size_rejects_oversized() {
        let rule = MaxPositionSize { max_fraction: 0.10 };
        let state = snapshot(10000.0);
        // 1 BTC at 50000 = 50000 notional, equity 10000 => 500% >> 10%
        let req = order(dec!(1), dec!(50000));
        assert!(!rule.check(&req, &state).is_approve());
    }
}