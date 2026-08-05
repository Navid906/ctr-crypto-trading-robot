//! Risk state tracking.

use serde::{Deserialize, Serialize};

/// A snapshot of the current risk state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskSnapshot {
    /// Current account equity.
    pub current_equity: f64,
    /// Starting equity at the beginning of the day.
    pub starting_equity: f64,
    /// Peak equity (for drawdown calculation).
    pub peak_equity: f64,
    /// Today's P&L.
    pub daily_pnl: f64,
    /// Current open exposure (notional).
    pub open_exposure: f64,
    /// Current best bid/ask spread (fraction of mid).
    pub spread: f64,
    /// Current annualized volatility.
    pub volatility: f64,
    /// Current funding rate.
    pub funding_rate: f64,
    /// 24h volume in quote currency.
    pub volume_24h: f64,
}

impl Default for RiskSnapshot {
    fn default() -> Self {
        Self {
            current_equity: 10000.0,
            starting_equity: 10000.0,
            peak_equity: 10000.0,
            daily_pnl: 0.0,
            open_exposure: 0.0,
            spread: 0.0,
            volatility: 0.0,
            funding_rate: 0.0,
            volume_24h: 0.0,
        }
    }
}

/// The mutable risk state, updated by the portfolio engine.
#[derive(Debug, Clone)]
pub struct RiskState {
    /// The current snapshot.
    pub snapshot: RiskSnapshot,
    /// Whether the kill switch is armed.
    pub kill_switch: bool,
    /// Whether news pause is active.
    pub news_pause: bool,
    /// Whether emergency flatten is in progress.
    pub emergency_flatten: bool,
}

impl Default for RiskState {
    fn default() -> Self {
        Self {
            snapshot: RiskSnapshot::default(),
            kill_switch: false,
            news_pause: false,
            emergency_flatten: false,
        }
    }
}

impl RiskState {
    /// Create a new risk state with the given starting equity.
    #[must_use]
    pub fn new(starting_equity: f64) -> Self {
        Self {
            snapshot: RiskSnapshot {
                current_equity: starting_equity,
                starting_equity,
                peak_equity: starting_equity,
                ..RiskSnapshot::default()
            },
            ..Self::default()
        }
    }

    /// Update the equity and P&L.
    pub fn update_equity(&mut self, new_equity: f64) {
        self.snapshot.daily_pnl = new_equity - self.snapshot.starting_equity;
        self.snapshot.current_equity = new_equity;
        if new_equity > self.snapshot.peak_equity {
            self.snapshot.peak_equity = new_equity;
        }
    }

    /// Arm the kill switch.
    pub fn arm_kill_switch(&mut self) {
        self.kill_switch = true;
    }

    /// Disarm the kill switch.
    pub fn disarm_kill_switch(&mut self) {
        self.kill_switch = false;
    }

    /// Activate news pause.
    pub fn activate_news_pause(&mut self) {
        self.news_pause = true;
    }

    /// Deactivate news pause.
    pub fn deactivate_news_pause(&mut self) {
        self.news_pause = false;
    }

    /// Trigger emergency flatten.
    pub fn trigger_emergency_flatten(&mut self) {
        self.emergency_flatten = true;
        self.kill_switch = true;
    }

    /// Get a snapshot of the current state.
    #[must_use]
    pub fn snapshot(&self) -> RiskSnapshot {
        self.snapshot.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_updates_equity() {
        let mut state = RiskState::new(10000.0);
        state.update_equity(10500.0);
        assert_eq!(state.snapshot.current_equity, 10500.0);
        assert_eq!(state.snapshot.peak_equity, 10500.0);
        assert_eq!(state.snapshot.daily_pnl, 500.0);
    }

    #[test]
    fn kill_switch_flows_to_emergency() {
        let mut state = RiskState::new(10000.0);
        state.trigger_emergency_flatten();
        assert!(state.kill_switch);
        assert!(state.emergency_flatten);
    }
}