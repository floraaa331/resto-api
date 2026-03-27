use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Physical restaurant table.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Table {
    pub id: Uuid,
    pub number: i32,
    pub capacity: i32,
    pub status: TableStatus,
    pub location: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Possible states of a restaurant table.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TableStatus {
    Free,
    Occupied,
    Reserved,
    Cleaning,
}

impl std::fmt::Display for TableStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TableStatus::Free => write!(f, "free"),
            TableStatus::Occupied => write!(f, "occupied"),
            TableStatus::Reserved => write!(f, "reserved"),
            TableStatus::Cleaning => write!(f, "cleaning"),
        }
    }
}

/// Request body for updating a table's status.
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateTableStatusRequest {
    pub status: TableStatus,
}
