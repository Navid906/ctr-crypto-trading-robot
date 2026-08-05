//! Average True Range.

use rust_decimal::{Decimal, prelude::*};

/// ATR calculator.
pub struct Atr {
    period: usize,
    true_ranges: Vec<Decimal>,
    prev_close: Option<Decimal>,
}

impl Atr {
    #[must_use]
    pub fn new(period: usize) -> Self {
        Self { period, true_ranges: Vec::new(), prev_close: None }
    }
    
    /// Push a new candle (high, low, close) and return the ATR if enough data.
    pub fn push(&mut self, high: Decimal, low: Decimal, close: Decimal) -> Option<Decimal> {
        let tr = match self.prev_close {
            None => high - low,
            Some(prev) => {
                let d1 = high - low;
                let d2 = (high - prev).abs();
                let d3 = (low - prev).abs();
                d1.max(d2).max(d3)
            }
        };
        self.prev_close = Some(close);
        self.true_ranges.push(tr);
        if self.true_ranges.len() > self.period {
            self.true_ranges.remove(0);
        }
        if self.true_ranges.len() == self.period {
            let sum: Decimal = self.true_ranges.iter().sum();
            Some(sum / Decimal::from(self.period))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    
    #[test]
    fn computes_atr() {
        let mut atr = Atr::new(3);
        atr.push(dec!(10), dec!(8), dec!(9));
        atr.push(dec!(11), dec!(9), dec!(10));
        let val = atr.push(dec!(12), dec!(10), dec!(11));
        assert!(val.is_some());
    }
}