//! Exchange timestamp handling.
//!
//! Exchanges report timestamps in milliseconds since the Unix epoch. We wrap
//! this in a newtype to prevent unit confusion and to provide monotonic
//! ordering guarantees.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::Error;

/// A timestamp in milliseconds since the Unix epoch, as reported by exchanges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ExchangeTimestamp(i64);

impl ExchangeTimestamp {
    /// Construct from raw milliseconds since the Unix epoch.
    #[must_use]
    pub const fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    /// The current wall-clock time in milliseconds.
    #[must_use]
    pub fn now() -> Self {
        Self(
            OffsetDateTime::now_utc()
                .unix_timestamp_nanos()
                .div_euclid(1_000_000) as i64,
        )
    }

    /// Raw milliseconds since the Unix epoch.
    #[must_use]
    pub const fn as_millis(&self) -> i64 {
        self.0
    }

    /// Convert to an [`OffsetDateTime`].
    #[must_use]
    pub fn to_datetime(&self) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp_nanos(self.0 as i128 * 1_000_000)
            .unwrap_or(OffsetDateTime::UNIX_EPOCH)
    }

    /// The duration in milliseconds between two timestamps.
    #[must_use]
    pub fn duration_ms(&self, other: Self) -> i64 {
        self.0 - other.0
    }
}

impl fmt::Display for ExchangeTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for ExchangeTimestamp {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let millis: i64 = s
            .parse()
            .map_err(|_| Error::Parse {
                what: "exchange timestamp",
                value: s.to_string(),
            })?;
        Ok(Self(millis))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Result;
    use test_case::test_case;

    #[test]
    fn now_is_recent() {
        let now = ExchangeTimestamp::now();
        let reference = ExchangeTimestamp::from_millis(1_700_000_000_000);
        assert!(now.as_millis() > reference.as_millis());
    }

    #[test]
    fn duration_is_signed() {
        let a = ExchangeTimestamp::from_millis(100);
        let b = ExchangeTimestamp::from_millis(50);
        assert_eq!(a.duration_ms(b), 50);
        assert_eq!(b.duration_ms(a), -50);
    }

    #[test_case("1700000000000" => Ok(ExchangeTimestamp::from_millis(1_700_000_000_000)))]
    #[test_case("not-a-number" => matches Err(Error::Parse { .. }))]
    fn parses(input: &str) -> Result<ExchangeTimestamp> {
        input.parse()
    }

    #[test]
    fn serde_round_trip() {
        let ts = ExchangeTimestamp::from_millis(1_700_000_000_000);
        let json = serde_json::to_string(&ts).unwrap_or_else(|_| String::new());
        assert_eq!(json, "1700000000000");
        let back: ExchangeTimestamp = serde_json::from_str(&json).unwrap_or_else(|_| {
            ExchangeTimestamp::from_millis(0)
        });
        assert_eq!(back, ts);
    }
}