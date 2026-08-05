//! Sequence tracking for gap detection.

use crate::MarketDataError;

/// Tracks the last seen sequence number per symbol.
pub struct SequenceTracker {
    last_seq: std::collections::HashMap<String, u64>,
    gaps: u64,
}

impl SequenceTracker {
    #[must_use]
    pub fn new() -> Self {
        Self { last_seq: std::collections::HashMap::new(), gaps: 0 }
    }
    
    /// Validate an incoming sequence number.
    ///
    /// Returns Ok(()) if the sequence is contiguous or the first for
    /// this symbol. Returns Err with a SequenceGap if a gap is detected.
    ///
    /// # Errors
    /// Returns [MarketDataError::SequenceGap] when a gap is detected.
    pub fn validate(&mut self, symbol: &str, seq: u64) -> crate::Result<()> {
        if let Some(&last) = self.last_seq.get(symbol) {
            if seq != last + 1 {
                self.gaps += 1;
                return Err(MarketDataError::SequenceGap { expected: last + 1, got: seq });
            }
        }
        self.last_seq.insert(symbol.to_string(), seq);
        Ok(())
    }
    
    /// The number of detected gaps.
    #[must_use]
    pub fn gap_count(&self) -> u64 { self.gaps }
}

impl Default for SequenceTracker {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn accepts_sequential() {
        let mut tracker = SequenceTracker::new();
        assert!(tracker.validate("BTC/USDT", 1).is_ok());
        assert!(tracker.validate("BTC/USDT", 2).is_ok());
        assert!(tracker.validate("BTC/USDT", 3).is_ok());
        assert_eq!(tracker.gap_count(), 0);
    }
    
    #[test]
    fn detects_gap() {
        let mut tracker = SequenceTracker::new();
        tracker.validate("BTC/USDT", 1).expect("first");
        tracker.validate("BTC/USDT", 2).expect("second");
        assert!(tracker.validate("BTC/USDT", 5).is_err());
        assert_eq!(tracker.gap_count(), 1);
    }
}