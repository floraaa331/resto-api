use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use redis::AsyncCommands;
use uuid::Uuid;
use validator::Validate;

use crate::{
    errors::{AppError, AppResult},
    models::menu_item::{CreateMenuItemRequest, MenuItem, UpdateMenuItemRequest},
    state::AppState,
};

const MENU_CACHE_KEY: &str = "menu:all";
const MENU_CACHE_TTL_SECONDS: u64 = 60;

/// GET /api/v1/menu — list all available menu items (Redis-cached, TTL 60s).
pub async fn list_menu(State(state): State<AppState>) -> AppResult<Json<Vec<MenuItem>>> {
    let mut redis = state.redis.clone();

    // Try cache first
    if let Ok(cached) = redis.get::<_, String>(MENU_CACHE_KEY).await {
        if let Ok(items) = serde_json::from_str::<Vec<MenuItem>>(&cached) {
            tracing::debug!("Menu served from cache");
            return Ok(Json(items));
        }
    }

    // Cache miss — query database
    let items = sqlx::query_as::<_, MenuItem>(
        "SELECT id, name, description, price, category, is_available, \
         preparation_time_minutes, image_url, created_at \
         FROM menu_items \
         ORDER BY category, name",
    )
    .fetch_all(&state.db)
    .await?;

    // Populate cache (best-effort — don't fail the request on cache errors)
    if let Ok(serialized) = serde_json::to_string(&items) {
        let _: Result<(), _> = redis
            .set_ex(MENU_CACHE_KEY, serialized, MENU_CACHE_TTL_SECONDS)
            .await;
    }

    Ok(Json(items))
}

/// POST /api/v1/menu — create a new menu item [AUTH required].
pub async fn create_menu_item(
    State(state): State<AppState>,
    Json(req): Json<CreateMenuItemRequest>,
) -> AppResult<(StatusCode, Json<MenuItem>)> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let item = sqlx::query_as::<_, MenuItem>(
        "INSERT INTO menu_items \
         (name, description, price, category, is_available, preparation_time_minutes, image_url) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, name, description, price, category, is_available, \
                   preparation_time_minutes, image_url, created_at",
    )
    .bind(&req.name)
    .bind(&req.description)
    .bind(req.price)
    .bind(&req.category)
    .bind(req.is_available.unwrap_or(true))
    .bind(req.preparation_time_minutes.unwrap_or(15))
    .bind(&req.image_url)
    .fetch_one(&state.db)
    .await?;

    invalidate_menu_cache(&state).await;

    tracing::info!(menu_item_id = %item.id, name = %item.name, "Menu item created");
    Ok((StatusCode::CREATED, Json(item)))
}

/// PUT /api/v1/menu/:id — update an existing menu item [AUTH required].
pub async fn update_menu_item(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateMenuItemRequest>,
) -> AppResult<Json<MenuItem>> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Fetch existing to apply partial updates
    let existing = sqlx::query_as::<_, MenuItem>(
        "SELECT id, name, description, price, category, is_available, \
         preparation_time_minutes, image_url, created_at \
         FROM menu_items WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Menu item {id} not found")))?;

    let updated = sqlx::query_as::<_, MenuItem>(
        "UPDATE menu_items SET \
         name                     = $1, \
         description              = $2, \
         price                    = $3, \
         category                 = $4, \
         is_available             = $5, \
         preparation_time_minutes = $6, \
         image_url                = $7 \
         WHERE id = $8 \
         RETURNING id, name, description, price, category, is_available, \
                   preparation_time_minutes, image_url, created_at",
    )
    .bind(req.name.as_deref().unwrap_or(&existing.name))
    .bind(req.description.as_ref().or(existing.description.as_ref()))
    .bind(req.price.unwrap_or_else(|| {
        use std::str::FromStr;
        f64::from_str(&existing.price.to_string()).unwrap_or(0.0)
    }))
    .bind(req.category.as_deref().unwrap_or(&existing.category))
    .bind(req.is_available.unwrap_or(existing.is_available))
    .bind(req.preparation_time_minutes.unwrap_or(existing.preparation_time_minutes))
    .bind(req.image_url.as_ref().or(existing.image_url.as_ref()))
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    invalidate_menu_cache(&state).await;

    tracing::info!(menu_item_id = %id, "Menu item updated");
    Ok(Json(updated))
}

/// DELETE /api/v1/menu/:id — remove a menu item [AUTH required].
pub async fn delete_menu_item(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let result = sqlx::query("DELETE FROM menu_items WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Menu item {id} not found")));
    }

    invalidate_menu_cache(&state).await;

    tracing::info!(menu_item_id = %id, "Menu item deleted");
    Ok(StatusCode::NO_CONTENT)
}

/// Invalidate the menu cache after any write operation (best-effort).
async fn invalidate_menu_cache(state: &AppState) {
    let mut redis = state.redis.clone();
    let _: Result<(), _> = redis.del(MENU_CACHE_KEY).await;
}
