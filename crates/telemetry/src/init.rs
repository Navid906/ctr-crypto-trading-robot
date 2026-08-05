//! Telemetry initialization.

use metrics_exporter_prometheus::PrometheusBuilder;
use tracing_subscriber::EnvFilter;

/// Configuration for telemetry initialization.
#[derive(Debug, Clone)]
pub struct TelemetryConfig {
    /// The log level filter (e.g. "info,ctr=debug").
    pub log_filter: String,
    /// Whether to emit JSON-formatted logs.
    pub json: bool,
    /// The Prometheus metrics bind address.
    pub metrics_bind: String,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            log_filter: "info".into(),
            json: true,
            metrics_bind: "127.0.0.1:9090".into(),
        }
    }
}

/// A handle to the initialized telemetry subsystem.
///
/// Dropping this handle shuts down the metrics exporter and log flush.
pub struct TelemetryHandle {
    metrics_handle: Option<metrics_exporter_prometheus::PrometheusHandle>,
    _guard: Option<tracing_appender::non_blocking::WorkerGuard>,
}

impl std::fmt::Debug for TelemetryHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelemetryHandle")
            .field("metrics_active", &self.metrics_handle.is_some())
            .finish_non_exhaustive()
    }
}

impl TelemetryHandle {
    /// Render the current Prometheus metrics as a string.
    ///
    /// # Errors
    /// Returns an error when the metrics registry is not available.
    pub fn render_metrics(&self) -> anyhow::Result<String> {
        let handle = self
            .metrics_handle
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("metrics exporter not initialized"))?;
        Ok(handle.render())
    }
}

/// Initialize the telemetry subsystem.
///
/// Sets up structured JSON logging and the Prometheus metrics exporter.
/// Returns a handle that must be kept alive for the lifetime of the process.
///
/// # Errors
/// Returns an error when the metrics exporter fails to bind.
pub fn init_telemetry(config: &TelemetryConfig) -> anyhow::Result<TelemetryHandle> {
    let filter = EnvFilter::try_new(&config.log_filter)
        .map_err(|e| anyhow::anyhow!("invalid log filter: {e}"))?;

    let (non_blocking, guard) = tracing_appender::non_blocking(std::io::stdout());
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(non_blocking);

    if config.json {
        subscriber
            .json()
            .with_current_span(true)
            .with_span_list(true)
            .init();
    } else {
        subscriber.init();
    }

    let metrics_handle = PrometheusBuilder::new()
        .with_http_listener(config.metrics_bind.parse().unwrap_or_else(|_| std::net::SocketAddr::from(([127, 0, 0, 1], 9090))))
        .install_recorder()
        .map_err(|e| anyhow::anyhow!("failed to install metrics recorder: {e}"))?;

    tracing::info!(
        metrics_bind = %config.metrics_bind,
        json = config.json,
        "telemetry initialized"
    );

    Ok(TelemetryHandle {
        metrics_handle: Some(metrics_handle),
        _guard: Some(guard),
    })
}

/// A no-op telemetry handle for testing.
#[must_use]
pub fn no_op() -> TelemetryHandle {
    TelemetryHandle {
        metrics_handle: None,
        _guard: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_sane() {
        let config = TelemetryConfig::default();
        assert!(!config.log_filter.is_empty());
        assert!(config.json);
    }

    #[test]
    fn no_op_handle_has_no_metrics() {
        let handle = no_op();
        assert!(handle.render_metrics().is_err());
    }
}