//! Dashboard API server.

use std::sync::Arc;
use axum::{Router, routing::get, extract::State, Json};
use serde::Serialize;

/// Shared application state for the API.
#[derive(Debug, Clone)]
pub struct AppState {
    pub version: String,
    pub started_at: ctr_core::ExchangeTimestamp,
}

/// Health check response.
#[derive(Debug, Clone, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub uptime_seconds: i64,
}

/// Build the API router.
#[must_use]
pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/status", get(status))
        .with_state(state)
}

/// Health check endpoint.
async fn health(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let uptime_ms = ctr_core::ExchangeTimestamp::now().as_millis() - state.started_at.as_millis();
    Json(HealthResponse {
        status: "ok".into(),
        version: state.version.clone(),
        uptime_seconds: uptime_ms / 1000,
    })
}

/// Status endpoint.
async fn status(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "running",
        "version": state.version,
        "started_at": state.started_at.as_millis(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tower::ServiceExt;
    use axum::body::Body;
    use axum::http::Request;

    #[tokio::test]
    async fn health_endpoint_works() {
        let state = Arc::new(AppState {
            version: "0.1.0".into(),
            started_at: ctr_core::ExchangeTimestamp::now(),
        });
        let app = build_router(state);
        let response = app
            .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap_or_else(|_| panic!("req")))
            .await
            .unwrap_or_else(|_| panic!("resp"));
        assert_eq!(response.status(), axum::http::StatusCode::OK);
    }
}