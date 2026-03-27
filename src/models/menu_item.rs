use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// A single item on the restaurant menu.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct MenuItem {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub category: String,
    pub is_available: bool,
    pub preparation_time_minutes: i32,
    pub image_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Request body for creating a menu item.
#[derive(Debug, Deserialize, Validate)]
pub struct CreateMenuItemRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: String,

    #[validate(length(max = 2000))]
    pub description: Option<String>,

    #[validate(range(min = 0.01))]
    pub price: f64,

    #[validate(length(min = 1, max = 100))]
    pub category: String,

    pub is_available: Option<bool>,

    #[validate(range(min = 0, max = 180))]
    pub preparation_time_minutes: Option<i32>,

    #[validate(url)]
    pub image_url: Option<String>,
}

/// Request body for updating a menu item (all fields optional).
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateMenuItemRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,

    #[validate(length(max = 2000))]
    pub description: Option<String>,

    #[validate(range(min = 0.01))]
    pub price: Option<f64>,

    #[validate(length(min = 1, max = 100))]
    pub category: Option<String>,

    pub is_available: Option<bool>,

    #[validate(range(min = 0, max = 180))]
    pub preparation_time_minutes: Option<i32>,

    pub image_url: Option<String>,
}
