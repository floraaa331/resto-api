use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    errors::{AppError, AppResult},
    models::order::{
        CreateOrderRequest, Order, OrderStatus, PaginatedResponse, PaginationParams,
        UpdateOrderStatusRequest,
    },
    state::AppState,
};

/// POST /api/v1/orders — create a new order.
pub async fn create_order(
    State(state): State<AppState>,
    Json(req): Json<CreateOrderRequest>,
) -> AppResult<(StatusCode, Json<Order>)> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Verify the table exists
    let table_exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM tables WHERE id = $1)")
        .bind(req.table_id)
        .fetch_one(&state.db)
        .await?;

    if !table_exists {
        return Err(AppError::NotFound(format!("Table {} not found", req.table_id)));
    }

    // Calculate total from provided items (prices are captured at order time)
    let total_amount: f64 = req.items.iter().map(|i| i.line_total()).sum();

    let items_json = serde_json::to_value(&req.items)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to serialize items: {e}")))?;

    let order = sqlx::query_as::<_, Order>(
        "INSERT INTO orders (table_id, items, total_amount, notes) \
         VALUES ($1, $2, $3, $4) \
         RETURNING id, table_id, status, items, total_amount, notes, created_at, updated_at",
    )
    .bind(req.table_id)
    .bind(items_json)
    .bind(total_amount)
    .bind(&req.notes)
    .fetch_one(&state.db)
    .await?;

    tracing::info!(
        order_id = %order.id,
        table_id = %req.table_id,
        total = total_amount,
        "Order created"
    );

    Ok((StatusCode::CREATED, Json(order)))
}

/// GET /api/v1/orders/:id — retrieve a single order by ID.
pub async fn get_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Order>> {
    let order = sqlx::query_as::<_, Order>(
        "SELECT id, table_id, status, items, total_amount, notes, created_at, updated_at \
         FROM orders WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Order {id} not found")))?;

    Ok(Json(order))
}

/// GET /api/v1/orders — paginated list of orders.
pub async fn list_orders(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<Order>>> {
    let (limit, offset) = pagination.to_limit_offset();

    let orders = sqlx::query_as::<_, Order>(
        "SELECT id, table_id, status, items, total_amount, notes, created_at, updated_at \
         FROM orders \
         ORDER BY created_at DESC \
         LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.db)
    .await?;

    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM orders")
        .fetch_one(&state.db)
        .await?;

    Ok(Json(PaginatedResponse {
        data: orders,
        page: pagination.page,
        limit: pagination.limit,
        total,
    }))
}

/// PATCH /api/v1/orders/:id/status — advance an order's status [AUTH required].
pub async fn update_order_status(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateOrderStatusRequest>,
) -> AppResult<Json<Order>> {
    // Prevent updating cancelled/delivered orders
    let current_status: String =
        sqlx::query_scalar("SELECT status FROM orders WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Order {id} not found")))?;

    if current_status == "cancelled" || current_status == "delivered" {
        return Err(AppError::Conflict(format!(
            "Cannot update order in terminal status '{current_status}'"
        )));
    }

    let order = sqlx::query_as::<_, Order>(
        "UPDATE orders SET status = $1 \
         WHERE id = $2 \
         RETURNING id, table_id, status, items, total_amount, notes, created_at, updated_at",
    )
    .bind(req.status.to_string())
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    tracing::info!(order_id = %id, new_status = %req.status, "Order status updated");
    Ok(Json(order))
}

/// DELETE /api/v1/orders/:id — cancel an order [AUTH required].
pub async fn cancel_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let current_status: String =
        sqlx::query_scalar("SELECT status FROM orders WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Order {id} not found")))?;

    if current_status == "delivered" {
        return Err(AppError::Conflict(
            "Cannot cancel an already delivered order".to_string(),
        ));
    }

    sqlx::query("UPDATE orders SET status = $1 WHERE id = $2")
        .bind(OrderStatus::Cancelled.to_string())
        .bind(id)
        .execute(&state.db)
        .await?;

    tracing::info!(order_id = %id, "Order cancelled");
    Ok(StatusCode::NO_CONTENT)
}
