//! The risk engine — absolute authority over all trading decisions.
//!
//! The risk engine is the single gatekeeper through which all order requests
//! must pass. No component — including the AI — can submit an order without
//! passing through the risk engine's validation. The risk engine enforces:
//!
//! - Maximum daily loss
//! - Maximum drawdown
//! - Maximum leverage
//! - Maximum position size
//! - Maximum exposure
//! - Volatility filters
//! - Spread filters
//! - Liquidity filters
//! - Funding-rate filters
//! - News pause mode
//! - Kill switch
//! - Emergency flatten

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

pub mod engine;
pub mod error;
pub mod rules;
pub mod state;

pub use engine::RiskEngine;
pub use error::{RiskError, Result};
pub use rules::{RiskCheck, RiskRule, RiskVerdict};
pub use state::{RiskState, RiskSnapshot};