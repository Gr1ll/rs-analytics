use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Event {
    pub id: Uuid,
    pub source: String,
    pub event_type: String,
    pub timestamp: DateTime<Utc>,
    pub properties: serde_json::Value,
    pub received_at: DateTime<Utc>,
}

/// Payload accepted by `POST /events`.
#[derive(Debug, Deserialize)]
pub struct NewEvent {
    pub event_type: String,
    pub timestamp: Option<DateTime<Utc>>,
    #[serde(default = "default_properties")]
    pub properties: serde_json::Value,
}

fn default_properties() -> serde_json::Value {
    serde_json::json!({})
}

#[derive(Debug, Default, Deserialize)]
pub struct EventFilter {
    pub event_type: Option<String>,
    pub source: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    #[serde(default = "default_limit")]
    pub limit: i64,
}

pub const MAX_LIMIT: i64 = 1000;

fn default_limit() -> i64 {
    100
}
