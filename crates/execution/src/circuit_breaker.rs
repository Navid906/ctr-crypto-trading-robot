//! Circuit breaker for exchange connections.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use parking_lot::RwLock;

/// Circuit breaker states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

/// A circuit breaker that trips after N consecutive failures.
pub struct CircuitBreaker {
    name: String,
    failure_threshold: u64,
    recovery_timeout: Duration,
    failure_count: AtomicU64,
    state: RwLock<CircuitState>,
    opened_at: RwLock<Option<Instant>>,
}

impl CircuitBreaker {
    #[must_use]
    pub fn new(name: impl Into<String>, failure_threshold: u64, recovery_timeout: Duration) -> Self {
        Self {
            name: name.into(),
            failure_threshold,
            recovery_timeout,
            failure_count: AtomicU64::new(0),
            state: RwLock::new(CircuitState::Closed),
            opened_at: RwLock::new(None),
        }
    }
    
    /// Check if requests are allowed (circuit is closed or half-open).
    pub fn allow_request(&self) -> bool {
        let state = *self.state.read();
        match state {
            CircuitState::Closed => true,
            CircuitState::Open => {
                if let Some(opened) = *self.opened_at.read() {
                    if opened.elapsed() >= self.recovery_timeout {
                        *self.state.write() = CircuitState::HalfOpen;
                        return true;
                    }
                }
                false
            }
            CircuitState::HalfOpen => true,
        }
    }
    
    /// Record a successful request.
    pub fn record_success(&self) {
        self.failure_count.store(0, Ordering::Relaxed);
        *self.state.write() = CircuitState::Closed;
        *self.opened_at.write() = None;
    }
    
    /// Record a failed request.
    pub fn record_failure(&self) {
        let count = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;
        if count >= self.failure_threshold {
            *self.state.write() = CircuitState::Open;
            *self.opened_at.write() = Some(Instant::now());
        }
    }
    
    /// Current state.
    #[must_use]
    pub fn state(&self) -> CircuitState { *self.state.read() }
    
    /// The breaker name.
    #[must_use]
    pub fn name(&self) -> &str { &self.name }
}

impl std::fmt::Debug for CircuitBreaker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CircuitBreaker")
            .field("name", &self.name)
            .field("state", &self.state())
            .field("failures", &self.failure_count.load(Ordering::Relaxed))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn trips_after_threshold() {
        let cb = CircuitBreaker::new("test", 3, Duration::from_secs(1));
        assert_eq!(cb.state(), CircuitState::Closed);
        cb.record_failure();
        cb.record_failure();
        assert_eq!(cb.state(), CircuitState::Closed);
        cb.record_failure();
        assert_eq!(cb.state(), CircuitState::Open);
        assert!(!cb.allow_request());
    }
    
    #[test]
    fn success_resets() {
        let cb = CircuitBreaker::new("test", 2, Duration::from_secs(1));
        cb.record_failure();
        cb.record_failure();
        assert_eq!(cb.state(), CircuitState::Open);
        cb.record_success();
        assert_eq!(cb.state(), CircuitState::Closed);
    }
}