use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{errors::AppError, state::AppState};

/// JWT claims embedded in every issued token.
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub iat: i64,
    pub exp: i64,
}

/// Request body for `POST /api/v1/auth/token`.
#[derive(Debug, Deserialize)]
pub struct TokenRequest {
    pub secret: String,
}

/// Response body containing the signed JWT.
#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub token: String,
    pub expires_in: i64,
}

const TOKEN_VALIDITY_HOURS: i64 = 24;

/// POST /api/v1/auth/token — exchange the restaurant secret for a JWT.
pub async fn issue_token(
    State(state): State<AppState>,
    Json(req): Json<TokenRequest>,
) -> impl IntoResponse {
    if req.secret != state.config.restaurant_secret {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "unauthorized", "message": "Invalid secret" })),
        )
            .into_response();
    }

    let now = Utc::now().timestamp();
    let expires_in = TOKEN_VALIDITY_HOURS * 3600;

    let claims = Claims {
        sub: "restaurant-admin".to_string(),
        role: "admin".to_string(),
        iat: now,
        exp: now + expires_in,
    };

    let token = match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.config.jwt_secret.as_bytes()),
    ) {
        Ok(t) => t,
        Err(e) => {
            tracing::error!(error = %e, "Failed to sign JWT");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "internal_error", "message": "Token generation failed" })),
            )
                .into_response();
        }
    };

    (
        StatusCode::OK,
        Json(TokenResponse { token, expires_in }),
    )
        .into_response()
}

/// Axum middleware that validates `Authorization: Bearer <token>` on protected routes.
pub async fn require_auth(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> impl IntoResponse {
    let token = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    let token = match token {
        Some(t) => t.to_string(),
        None => return AppError::Unauthorized.into_response(),
    };

    let validation = Validation::default();
    let result = decode::<Claims>(
        &token,
        &DecodingKey::from_secret(state.config.jwt_secret.as_bytes()),
        &validation,
    );

    match result {
        Ok(_) => next.run(req).await.into_response(),
        Err(e) => {
            tracing::debug!(error = %e, "JWT validation failed");
            AppError::Unauthorized.into_response()
        }
    }
}
