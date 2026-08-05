//! Simple Moving Average.

use rust_decimal::Decimal;
use smallvec::SmallVec;

/// Simple Moving Average calculator.
pub struct Sma {
    period: usize,
    values: SmallVec<[Decimal; 64]>,
    sum: Decimal,
}

impl Sma {
    #[must_use]
    pub fn new(period: usize) -> Self {
        Self { period, values: SmallVec::new(), sum: Decimal::ZERO }
    }
    
    /// Push a new value and return the current SMA if enough data.
    pub fn push(&mut self, value: Decimal) -> Option<Decimal> {
        self.sum += value;
        self.values.push(value);
        if self.values.len() > self.period {
            if let Some(old) = self.values.first() {
                self.sum -= *old;
            }
            self.values.remove(0);
        }
        if self.values.len() == self.period {
            Some(self.sum / Decimal::from(self.period))
        } else {
            None
        }
    }
    
    /// The current SMA value, if available.
    #[must_use]
    pub fn current(&self) -> Option<Decimal> {
        if self.values.len() == self.period {
            Some(self.sum / Decimal::from(self.period))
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
    fn computes_sma() {
        let mut sma = Sma::new(3);
        assert!(sma.push(dec!(1)).is_none());
        assert!(sma.push(dec!(2)).is_none());
        assert_eq!(sma.push(dec!(3)), Some(dec!(2)));
        assert_eq!(sma.push(dec!(4)), Some(dec!(3)));
    }
}