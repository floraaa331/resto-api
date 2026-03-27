use anyhow::{Context, Result};

/// Application configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct Config {
    /// PostgreSQL connection string
    pub database_url: String,
    /// Redis connection string
    pub redis_url: String,
    /// Secret key for JWT signing
    pub jwt_secret: String,
    /// Password to exchange for a JWT token
    pub restaurant_secret: String,
    /// Port to listen on
    pub port: u16,
    /// Log level filter (e.g. "info", "debug")
    pub rust_log: String,
    /// Allowed CORS origins (comma-separated)
    pub cors_origins: Vec<String>,
    /// SQLx connection pool max connections
    pub db_max_connections: u32,
    /// SQLx connection pool min connections
    pub db_min_connections: u32,
    /// Global request timeout in seconds
    pub request_timeout_seconds: u64,
    /// Rate limit: max requests per minute per IP
    pub rate_limit_rpm: u64,
}

impl Config {
    /// Load configuration from environment variables.
    ///
    /// All variables with defaults are optional; DATABASE_URL, REDIS_URL,
    /// JWT_SECRET and RESTAURANT_SECRET are required.
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        let database_url = std::env::var("DATABASE_URL")
            .context("DATABASE_URL must be set")?;

        let redis_url = std::env::var("REDIS_URL")
            .context("REDIS_URL must be set")?;

        let jwt_secret = std::env::var("JWT_SECRET")
            .context("JWT_SECRET must be set")?;

        let restaurant_secret = std::env::var("RESTAURANT_SECRET")
            .context("RESTAURANT_SECRET must be set")?;

        let port = std::env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .context("PORT must be a valid port number")?;

        let rust_log = std::env::var("RUST_LOG")
            .unwrap_or_else(|_| "info".to_string());

        let cors_origins = std::env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000,http://localhost:8080".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        let db_max_connections = std::env::var("DB_MAX_CONNECTIONS")
            .unwrap_or_else(|_| "20".to_string())
            .parse::<u32>()
            .context("DB_MAX_CONNECTIONS must be a number")?;

        let db_min_connections = std::env::var("DB_MIN_CONNECTIONS")
            .unwrap_or_else(|_| "5".to_string())
            .parse::<u32>()
            .context("DB_MIN_CONNECTIONS must be a number")?;

        let request_timeout_seconds = std::env::var("REQUEST_TIMEOUT_SECONDS")
            .unwrap_or_else(|_| "30".to_string())
            .parse::<u64>()
            .context("REQUEST_TIMEOUT_SECONDS must be a number")?;

        let rate_limit_rpm = std::env::var("RATE_LIMIT_RPM")
            .unwrap_or_else(|_| "200".to_string())
            .parse::<u64>()
            .context("RATE_LIMIT_RPM must be a number")?;

        Ok(Self {
            database_url,
            redis_url,
            jwt_secret,
            restaurant_secret,
            port,
            rust_log,
            cors_origins,
            db_max_connections,
            db_min_connections,
            request_timeout_seconds,
            rate_limit_rpm,
        })
    }
}
