//! AI advisory module.
//!
//! The AI is **strictly advisory-only**. It can analyze the market and
//! produce recommendations, but it CANNOT place orders. All order
//! requests must pass through the risk engine and execution engine.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented))]

pub mod advisor;
pub mod recommendation;

pub use advisor::AiAdvisor;
pub use recommendation::{Recommendation, RecommendationType};