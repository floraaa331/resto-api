use axum::{extract::State, Json};
use chrono::Utc;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{errors::AppResult, state::AppState};

const ANALYTICS_CACHE_TTL_SECONDS: u64 = 30;

/// Daily revenue summary returned by /analytics/summary.
#[derive(Debug, Serialize, Deserialize)]
pub struct DailySummary {
    pub date: String,
    pub total_revenue: f64,
    pub order_count: i64,
    pub average_order_value: f64,
    pub orders_by_status: Value,
}

/// A popular dish entry returned by /analytics/popular.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PopularDish {
    pub menu_item_id: String,
    pub name: String,
    pub times_ordered: i64,
    pub total_quantity: i64,
    pub total_revenue: f64,
}

/// Internal row type for revenue/order aggregation.
#[derive(sqlx::FromRow)]
struct SummaryRow {
    total_revenue: f64,
    order_count: i64,
}

/// Internal row type for status breakdown.
#[derive(sqlx::FromRow)]
struct StatusRow {
    status: String,
    count: i64,
}

/// GET /api/v1/analytics/summary — today's revenue, order count and average ticket [AUTH + Redis].
pub async fn summary(State(state): State<AppState>) -> AppResult<Json<DailySummary>> {
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let cache_key = format!("analytics:summary:{today}");

    let mut redis = state.redis.clone();

    // Try cache first
    if let Ok(cached) = redis.get::<_, String>(&cache_key).await {
        if let Ok(hit) = serde_json::from_str::<DailySummary>(&cached) {
            tracing::debug!("Analytics summary served from cache");
            return Ok(Json(hit));
        }
    }

    // Revenue and order count for today
    let row = sqlx::query_as::<_, SummaryRow>(
        r#"
        SELECT
            COALESCE(SUM(total_amount), 0)::float8 AS total_revenue,
            COUNT(*)::bigint                        AS order_count
        FROM orders
        WHERE created_at >= CURRENT_DATE
          AND status <> 'cancelled'
        "#,
    )
    .fetch_one(&state.db)
    .await?;

    let total_revenue = row.total_revenue;
    let order_count = row.order_count;
    let average_order_value = if order_count > 0 {
        total_revenue / order_count as f64
    } else {
        0.0
    };

    // Order breakdown by status for today
    let status_rows = sqlx::query_as::<_, StatusRow>(
        r#"
        SELECT status, COUNT(*)::bigint AS count
        FROM orders
        WHERE created_at >= CURRENT_DATE
        GROUP BY status
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let orders_by_status: Value = status_rows
        .iter()
        .fold(json!({}), |mut acc, row| {
            acc[&row.status] = json!(row.count);
            acc
        });

    let result = DailySummary {
        date: today,
        total_revenue,
        order_count,
        average_order_value,
        orders_by_status,
    };

    // Populate cache (best-effort — don't fail the request on cache errors)
    if let Ok(serialized) = serde_json::to_string(&result) {
        let _: Result<(), _> = redis
            .set_ex(&cache_key, serialized, ANALYTICS_CACHE_TTL_SECONDS)
            .await;
    }

    Ok(Json(result))
}

/// GET /api/v1/analytics/popular — top-10 most ordered dishes (last 30 days) [AUTH].
pub async fn popular_dishes(State(state): State<AppState>) -> AppResult<Json<Vec<PopularDish>>> {
    // Expand JSONB items array and aggregate across orders in the last 30 days.
    let dishes = sqlx::query_as::<_, PopularDish>(
        r#"
        SELECT
            (item->>'menu_item_id')::text                                  AS menu_item_id,
            (item->>'name')::text                                          AS name,
            COUNT(*)::bigint                                               AS times_ordered,
            COALESCE(SUM((item->>'quantity')::int), 0)::bigint             AS total_quantity,
            COALESCE(
                SUM((item->>'quantity')::int * (item->>'price_at_order')::float8), 0
            )::float8                                                      AS total_revenue
        FROM orders,
             jsonb_array_elements(items) AS item
        WHERE created_at >= NOW() - INTERVAL '30 days'
          AND status <> 'cancelled'
        GROUP BY item->>'menu_item_id', item->>'name'
        ORDER BY total_quantity DESC
        LIMIT 10
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(dishes))
}
