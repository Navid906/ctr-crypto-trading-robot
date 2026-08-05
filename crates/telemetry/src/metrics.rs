//! Metrics registry for CTR.
//!
//! Provides typed metric helpers that wrap the `metrics` crate, ensuring
//! consistent naming and labels across the platform.

use std::sync::OnceLock;

/// The global metrics registry handle.
static REGISTRY: OnceLock<MetricsRegistry> = OnceLock::new();

/// A typed wrapper around the metrics subsystem.
#[derive(Debug, Clone)]
pub struct MetricsRegistry;

impl MetricsRegistry {
    /// Initialize the global metrics registry.
    ///
    /// This is called once during telemetry initialization. Subsequent calls
    /// are no-ops.
    #[must_use]
    pub fn init() -> &'static Self {
        REGISTRY.get_or_init(|| Self)
    }

    /// Record an order submission.
    pub fn record_order_submitted(&self, exchange: &str, symbol: &str) {
        metrics::counter!(
            "ctr_orders_submitted_total",
            "exchange" => exchange.to_string(),
            "symbol" => symbol.to_string(),
        )
        .increment(1);
    }

    /// Record an order fill.
    pub fn record_order_filled(&self, exchange: &str, symbol: &str) {
        metrics::counter!(
            "ctr_orders_filled_total",
            "exchange" => exchange.to_string(),
            "symbol" => symbol.to_string(),
        )
        .increment(1);
    }

    /// Record an order rejection.
    pub fn record_order_rejected(&self, exchange: &str, reason: &str) {
        metrics::counter!(
            "ctr_orders_rejected_total",
            "exchange" => exchange.to_string(),
            "reason" => reason.to_string(),
        )
        .increment(1);
    }

    /// Record the current open position count.
    pub fn set_open_positions(&self, count: f64) {
        metrics::gauge!("ctr_open_positions").set(count);
    }

    /// Record the current equity.
    pub fn set_equity(&self, equity: f64) {
        metrics::gauge!("ctr_equity").set(equity);
    }

    /// Record a risk-engine rejection.
    pub fn record_risk_rejection(&self, rule: &str) {
        metrics::counter!(
            "ctr_risk_rejections_total",
            "rule" => rule.to_string(),
        )
        .increment(1);
    }

    /// Record the WebSocket connection state (1 = connected, 0 = disconnected).
    pub fn set_ws_connected(&self, exchange: &str, connected: bool) {
        metrics::gauge!(
            "ctr_ws_connected",
            "exchange" => exchange.to_string(),
        )
        .set(if connected { 1 } else { 0 });
    }

    /// Record a latency observation in milliseconds.
    pub fn record_latency(&self, operation: &str, ms: f64) {
        metrics::histogram!(
            "ctr_latency_ms",
            "operation" => operation.to_string(),
        )
        .record(ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_is_idempotent() {
        let a = MetricsRegistry::init();
        let b = MetricsRegistry::init();
        // Both return the same static reference.
        assert!(std::ptr::eq(a, b));
    }
}