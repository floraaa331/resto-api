use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    models::table::{Table, UpdateTableStatusRequest},
    state::AppState,
};

/// GET /api/v1/tables — list all tables with their current status.
pub async fn list_tables(State(state): State<AppState>) -> AppResult<Json<Vec<Table>>> {
    let tables = sqlx::query_as::<_, Table>(
        "SELECT id, number, capacity, status, location, created_at \
         FROM tables \
         ORDER BY number",
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(tables))
}

/// PUT /api/v1/tables/:id/status — update a table's status [AUTH required].
pub async fn update_table_status(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTableStatusRequest>,
) -> AppResult<Json<Table>> {
    let table = sqlx::query_as::<_, Table>(
        "UPDATE tables \
         SET status = $1 \
         WHERE id = $2 \
         RETURNING id, number, capacity, status, location, created_at",
    )
    .bind(req.status.to_string())
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Table {id} not found")))?;

    tracing::info!(table_id = %id, status = %req.status, "Table status updated");
    Ok(Json(table))
}
