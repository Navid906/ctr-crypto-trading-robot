//! AI recommendations.

use serde::{Deserialize, Serialize};

/// The type of a recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecommendationType {
    Buy,
    Sell,
    Hold,
    ReduceRisk,
    Flatten,
}

/// A recommendation from the AI advisor.
///
/// **IMPORTANT**: A recommendation is advisory-only. It is never directly
/// executed. Any order must be approved by the risk engine and routed
/// through the execution engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recommendation {
    pub symbol: String,
    pub recommendation_type: RecommendationType,
    pub confidence: f64,
    pub reasoning: String,
    pub timestamp: ctr_core::ExchangeTimestamp,
}

impl Recommendation {
    #[must_use]
    pub fn new(symbol: &str, recommendation_type: RecommendationType, confidence: f64, reasoning: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            recommendation_type,
            confidence,
            reasoning: reasoning.to_string(),
            timestamp: ctr_core::ExchangeTimestamp::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn creates_recommendation() {
        let rec = Recommendation::new("BTC/USDT", RecommendationType::Hold, 0.5, "neutral");
        assert_eq!(rec.symbol, "BTC/USDT");
        assert_eq!(rec.recommendation_type, RecommendationType::Hold);
    }
}