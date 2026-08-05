//! AI advisor.

use crate::recommendation::{Recommendation, RecommendationType};

/// The AI advisor.
///
/// The advisor analyzes market data and produces recommendations.
/// It has **no ability to place orders** — it is advisory-only.
pub struct AiAdvisor {
    name: String,
}

impl AiAdvisor {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
    
    /// The advisor name.
    #[must_use]
    pub fn name(&self) -> &str { &self.name }
    
    /// Produce a recommendation based on a simple momentum signal.
    ///
    /// This is a placeholder heuristic. In production, this would use a
    /// machine learning model. Regardless, the output is always advisory.
    #[must_use]
    pub fn analyze(&self, symbol: &str, price_change_pct: f64) -> Recommendation {
        let (rec_type, confidence, reasoning) = if price_change_pct > 2.0 {
            (RecommendationType::Buy, 0.6, "positive momentum detected")
        } else if price_change_pct < -2.0 {
            (RecommendationType::Sell, 0.6, "negative momentum detected")
        } else {
            (RecommendationType::Hold, 0.5, "no strong signal")
        };
        Recommendation::new(symbol, rec_type, confidence, reasoning)
    }
}

impl std::fmt::Debug for AiAdvisor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiAdvisor")
            .field("name", &self.name)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn advisor_recommends_buy_on_momentum() {
        let advisor = AiAdvisor::new("test");
        let rec = advisor.analyze("BTC/USDT", 5.0);
        assert_eq!(rec.recommendation_type, RecommendationType::Buy);
    }
    
    #[test]
    fn advisor_holds_by_default() {
        let advisor = AiAdvisor::new("test");
        let rec = advisor.analyze("BTC/USDT", 0.5);
        assert_eq!(rec.recommendation_type, RecommendationType::Hold);
    }
}