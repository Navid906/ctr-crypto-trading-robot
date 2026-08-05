//! Relative Strength Index.

use rust_decimal::{Decimal, prelude::*};

/// RSI calculator.
pub struct Rsi {
    period: usize,
    avg_gain: Decimal,
    avg_loss: Decimal,
    prev_price: Option<Decimal>,
    count: usize,
}

impl Rsi {
    #[must_use]
    pub fn new(period: usize) -> Self {
        Self { period, avg_gain: Decimal::ZERO, avg_loss: Decimal::ZERO, prev_price: None, count: 0 }
    }
    
    /// Push a new price and return the RSI if enough data.
    pub fn push(&mut self, price: Decimal) -> Option<Decimal> {
        let change = match self.prev_price {
            None => { self.prev_price = Some(price); self.count += 1; return None; }
            Some(prev) => price - prev,
        };
        self.prev_price = Some(price);
        self.count += 1;
        let (gain, loss) = if change >= Decimal::ZERO {
            (change, Decimal::ZERO)
        } else {
            (Decimal::ZERO, -change)
        };
        if self.count <= self.period {
            self.avg_gain += gain;
            self.avg_loss += loss;
            if self.count == self.period {
                self.avg_gain /= Decimal::from(self.period);
                self.avg_loss /= Decimal::from(self.period);
                return Some(self.calculate());
            }
            return None;
        }
        let m = Decimal::from(self.period);
        self.avg_gain = (self.avg_gain * (m - Decimal::ONE) + gain) / m;
        self.avg_loss = (self.avg_loss * (m - Decimal::ONE) + loss) / m;
        Some(self.calculate())
    }
    
    fn calculate(&self) -> Decimal {
        if self.avg_loss == Decimal::ZERO {
            return Decimal::from(100);
        }
        let rs = self.avg_gain / self.avg_loss;
        let hundred = Decimal::from(100);
        hundred - (hundred / (Decimal::ONE + rs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    
    #[test]
    fn computes_rsi() {
        let mut rsi = Rsi::new(14);
        for i in 1..=20 {
            rsi.push(dec!(100) + Decimal::from(i));
        }
        let val = rsi.push(dec!(121));
        assert!(val.is_some());
        let v = val.unwrap_or_else(|| dec!(50));
        assert!(v > dec!(50));
    }
}