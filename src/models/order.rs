use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// A restaurant order placed for a specific table.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Order {
    pub id: Uuid,
    pub table_id: Uuid,
    pub status: OrderStatus,
    pub items: serde_json::Value,
    pub total_amount: Decimal,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Lifecycle states of an order.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Preparing,
    Ready,
    Delivered,
    Cancelled,
}

impl std::fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderStatus::Pending => write!(f, "pending"),
            OrderStatus::Confirmed => write!(f, "confirmed"),
            OrderStatus::Preparing => write!(f, "preparing"),
            OrderStatus::Ready => write!(f, "ready"),
            OrderStatus::Delivered => write!(f, "delivered"),
            OrderStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

/// A single line item inside an order.
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct OrderItem {
    pub menu_item_id: Uuid,

    #[validate(length(min = 1, max = 255))]
    pub name: String,

    #[validate(range(min = 1, max = 50))]
    pub quantity: i32,

    /// Price captured at the moment the order was placed.
    #[validate(range(min = 0.0))]
    pub price_at_order: f64,
}

impl OrderItem {
    /// Calculate the line total for this item.
    pub fn line_total(&self) -> f64 {
        self.price_at_order * self.quantity as f64
    }
}

/// Request body for creating a new order.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateOrderRequest {
    pub table_id: Uuid,

    #[validate(length(min = 1))]
    #[validate(nested)]
    pub items: Vec<OrderItem>,

    #[validate(length(max = 500))]
    pub notes: Option<String>,
}

/// Request body for updating an order's status.
#[derive(Debug, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub status: OrderStatus,
}

/// Pagination query parameters.
#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_page() -> u32 { 1 }
fn default_limit() -> u32 { 20 }

impl PaginationParams {
    /// Clamp limit to [1, 100] and return (limit, offset).
    pub fn to_limit_offset(&self) -> (i64, i64) {
        let limit = self.limit.clamp(1, 100) as i64;
        let page = self.page.max(1) as i64;
        let offset = (page - 1) * limit;
        (limit, offset)
    }
}

/// Paginated response wrapper.
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T: Serialize> {
    pub data: Vec<T>,
    pub page: u32,
    pub limit: u32,
    pub total: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_item_line_total_is_correct() {
        let item = OrderItem {
            menu_item_id: Uuid::new_v4(),
            name: "Burger".to_string(),
            quantity: 3,
            price_at_order: 12.90,
        };
        let total = item.line_total();
        // 3 × 12.90 = 38.70
        assert!((total - 38.70).abs() < 0.001, "expected 38.70, got {total}");
    }

    #[test]
    fn pagination_clamps_limit_to_100() {
        let p = PaginationParams { page: 1, limit: 999 };
        let (limit, offset) = p.to_limit_offset();
        assert_eq!(limit, 100);
        assert_eq!(offset, 0);
    }

    #[test]
    fn pagination_calculates_offset_correctly() {
        let p = PaginationParams { page: 3, limit: 10 };
        let (limit, offset) = p.to_limit_offset();
        assert_eq!(limit, 10);
        assert_eq!(offset, 20);
    }
}
