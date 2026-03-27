use axum::{extract::State, http::StatusCode, Json};
use serde_json::{json, Value};

use crate::{errors::AppResult, state::AppState};

/// GET /health — basic liveness check (no external dependency checks).
pub async fn health(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "uptime_seconds": state.uptime_seconds(),
    }))
}

/// GET /ready — deep readiness check: verifies PG and Redis connectivity.
pub async fn ready(State(state): State<AppState>) -> AppResult<(StatusCode, Json<Value>)> {
    // Check PostgreSQL
    sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Readiness check: PostgreSQL unreachable");
            e
        })?;

    // Check Redis
    let mut redis = state.redis.clone();
    redis::cmd("PING")
        .query_async::<_, String>(&mut redis)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Readiness check: Redis unreachable");
            e
        })?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "status": "ready",
            "postgres": "ok",
            "redis": "ok",
        })),
    ))
}
