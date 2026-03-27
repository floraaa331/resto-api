use std::net::SocketAddr;
use std::time::Duration;

use axum::{
    http::{HeaderName, HeaderValue, Method},
    middleware,
    routing::{delete, get, patch, post, put},
    Router,
};
use redis::aio::ConnectionManager;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    cors::{AllowOrigin, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod config;
mod db;
mod errors;
mod handlers;
mod middleware;
mod models;
mod state;

use config::Config;
use handlers::{analytics, health, menu, orders, tables};
use middleware::auth::{issue_token, require_auth};
use middleware::rate_limit::rate_limit_middleware;
use state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── Configuration ─────────────────────────────────────────────────────────
    let config = Config::from_env()?;

    // ── Logging ───────────────────────────────────────────────────────────────
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| config.rust_log.clone().into()))
        .with(fmt::layer().json())
        .init();

    tracing::info!(version = env!("CARGO_PKG_VERSION"), "Starting RestoAPI");

    // ── Database ──────────────────────────────────────────────────────────────
    let db = db::create_pool(&config).await?;
    db::run_migrations(&db).await?;

    // ── Redis ─────────────────────────────────────────────────────────────────
    let redis_client = redis::Client::open(config.redis_url.clone())?;
    let redis = ConnectionManager::new(redis_client).await?;

    // ── Application state ─────────────────────────────────────────────────────
    let state = AppState::new(db, redis, config.clone());

    // ── CORS ──────────────────────────────────────────────────────────────────
    let allowed_origins: Vec<HeaderValue> = config
        .cors_origins
        .iter()
        .filter_map(|o| o.parse::<HeaderValue>().ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed_origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
        .allow_headers(tower_http::cors::Any);

    // ── Request ID header name ────────────────────────────────────────────────
    let x_request_id = HeaderName::from_static("x-request-id");

    // ── Protected route group (requires valid JWT) ────────────────────────────
    let protected = Router::new()
        .route("/api/v1/menu", post(menu::create_menu_item))
        .route(
            "/api/v1/menu/:id",
            put(menu::update_menu_item).delete(menu::delete_menu_item),
        )
        .route("/api/v1/tables/:id/status", put(tables::update_table_status))
        .route("/api/v1/orders/:id/status", patch(orders::update_order_status))
        .route("/api/v1/orders/:id", delete(orders::cancel_order))
        .route("/api/v1/analytics/summary", get(analytics::summary))
        .route("/api/v1/analytics/popular", get(analytics::popular_dishes))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_auth,
        ));

    // ── Public routes ─────────────────────────────────────────────────────────
    let public = Router::new()
        .route("/health", get(health::health))
        .route("/ready", get(health::ready))
        .route("/api/v1/auth/token", post(issue_token))
        .route("/api/v1/menu", get(menu::list_menu))
        .route("/api/v1/tables", get(tables::list_tables))
        .route(
            "/api/v1/orders",
            post(orders::create_order).get(orders::list_orders),
        )
        .route("/api/v1/orders/:id", get(orders::get_order));

    // ── Full router ───────────────────────────────────────────────────────────
    let app = Router::new()
        .merge(public)
        .merge(protected)
        .layer(
            ServiceBuilder::new()
                .layer(SetRequestIdLayer::new(x_request_id.clone(), MakeRequestUuid))
                .layer(PropagateRequestIdLayer::new(x_request_id))
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(cors)
                .layer(TimeoutLayer::new(Duration::from_secs(
                    config.request_timeout_seconds,
                ))),
        )
        .layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit_middleware,
        ))
        .with_state(state);

    // ── Bind & serve ──────────────────────────────────────────────────────────
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!(%addr, "Listening");

    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    tracing::info!("Server shut down gracefully");
    Ok(())
}

/// Wait for SIGTERM or SIGINT, then return so Axum can drain in-flight requests.
async fn shutdown_signal() {
    use tokio::signal;

    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("Shutdown signal received — draining in-flight requests…");
}
