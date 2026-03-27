use axum::{body::Body, http::Request};
use tower_http::trace::MakeSpan;
use tracing::Span;

/// Creates a tracing span for each incoming HTTP request, attaching the
/// `request_id` from the `X-Request-Id` header (injected by tower-http's
/// `SetRequestIdLayer` before this middleware runs).
#[derive(Clone, Debug, Default)]
pub struct RestaurantMakeSpan;

impl MakeSpan<Body> for RestaurantMakeSpan {
    fn make_span(&mut self, request: &Request<Body>) -> Span {
        let request_id = request
            .headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown");

        tracing::info_span!(
            "http_request",
            method     = %request.method(),
            uri        = %request.uri(),
            request_id = %request_id,
            status_code = tracing::field::Empty,
            latency_ms  = tracing::field::Empty,
        )
    }
}
