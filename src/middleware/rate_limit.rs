use axum::{
    body::Body,
    extract::ConnectInfo,
    http::Request,
    middleware::Next,
    response::IntoResponse,
};
use redis::AsyncCommands;
use std::net::SocketAddr;

use crate::{errors::AppError, state::AppState};

/// Redis sliding-window rate limiter: `limit` requests per 60-second window per IP.
///
/// Uses an atomic INCR + EXPIRE pattern:
/// 1. INCR `rate_limit:{ip}` — returns new request count in this window.
/// 2. If count == 1 (first request) → set EXPIRE to 60 seconds.
/// 3. If count > limit → return 429 with `Retry-After` header.
pub async fn rate_limit_middleware(
    axum::extract::State(state): axum::extract::State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request<Body>,
    next: Next,
) -> impl IntoResponse {
    let ip = addr.ip().to_string();
    let key = format!("rate_limit:{ip}");
    let limit = state.config.rate_limit_rpm;

    let mut redis = state.redis.clone();

    // Atomic INCR
    let count: u64 = match redis.incr::<_, _, u64>(&key, 1u64).await {
        Ok(c) => c,
        Err(e) => {
            // If Redis is unavailable, fail open (allow request through)
            tracing::warn!(error = %e, ip = %ip, "Rate limiter Redis error — allowing request");
            return next.run(req).await.into_response();
        }
    };

    // Set expiry only on first request in window
    if count == 1 {
        let _: Result<bool, _> = redis.expire(&key, 60i64).await;
    }

    if count > limit {
        // Calculate remaining TTL so the client knows when to retry
        let ttl: i64 = redis.ttl(&key).await.unwrap_or(60);
        let retry_after = ttl.max(1) as u64;

        tracing::warn!(ip = %ip, count, limit, "Rate limit exceeded");
        return AppError::TooManyRequests { retry_after }.into_response();
    }

    next.run(req).await.into_response()
}
