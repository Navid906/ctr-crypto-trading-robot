//! Exponential Moving Average.

use rust_decimal::Decimal;

/// Exponential Moving Average calculator.
pub struct Ema {
    period: usize,
    multiplier: Decimal,
    current: Option<Decimal>,
    count: usize,
}

impl Ema {
    #[must_use]
    pub fn new(period: usize) -> Self {
        let k = Decimal::from(2) / Decimal::from(period as i64 + 1);
        Self { period, multiplier: k, current: None, count: 0 }
    }
    
    /// Push a new value and return the current EMA.
    pub fn push(&mut self, value: Decimal) -> Decimal {
        self.count += 1;
        match self.current {
            None => {
                self.current = Some(value);
                value
            }
            Some(prev) => {
                let updated = (value - prev) * self.multiplier + prev;
                self.current = Some(updated);
                updated
            }
        }
    }
    
    /// The current EMA value.
    #[must_use]
    pub fn current(&self) -> Option<Decimal> { self.current }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    
    #[test]
    fn computes_ema() {
        let mut ema = Ema::new(10);
        ema.push(dec!(100));
        let v = ema.push(dec!(110));
        assert!(v > dec!(100));
        assert!(v < dec!(110));
    }
}