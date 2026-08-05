//! Telemetry and observability for CTR.
//!
//! Provides structured JSON logging via `tracing`, Prometheus metrics via
//! `metrics`, and a unified initialization entry point.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

pub mod init;
pub mod metrics;

pub use init::{init_telemetry, TelemetryConfig, TelemetryHandle};
pub use metrics::MetricsRegistry;