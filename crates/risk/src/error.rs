//! Error types for the risk engine.

/// Errors from the risk engine.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RiskError {
    /// An order was rejected by a risk rule.
    #[error("order rejected by risk rule '{rule}': {reason}")]
    Rejected { rule: String, reason: String },
    /// The kill switch is active.
    #[error("kill switch is active — all trading halted")]
    KillSwitchActive,
    /// News pause mode is active.
    #[error("news pause mode is active — trading suspended")]
    NewsPauseActive,
    /// Emergency flatten is in progress.
    #[error("emergency flatten in progress — new orders blocked")]
    EmergencyFlattenActive,
    /// The risk state is stale or unavailable.
    #[error("risk state unavailable: {0}")]
    StateUnavailable(String),
}

/// Convenience alias.
pub type Result<T> = std::result::Result<T, RiskError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kill_switch_display() {
        let err = RiskError::KillSwitchActive;
        assert!(err.to_string().contains("kill switch"));
    }
}