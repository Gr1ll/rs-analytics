use anyhow::Result;
use async_trait::async_trait;
use chrono::Utc;
use sqlx::PgPool;

use crate::model::{Event, EventFilter, MAX_LIMIT, NewEvent};

use super::Storage;

pub struct PostgresStorage {
    pool: PgPool,
}

impl PostgresStorage {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl Storage for PostgresStorage {
    async fn insert_event(&self, source: &str, event: NewEvent) -> Result<Event> {
        let timestamp = event.timestamp.unwrap_or_else(Utc::now);
        let row = sqlx::query_as::<_, Event>(
            r#"
            INSERT INTO events (source, event_type, "timestamp", properties)
            VALUES ($1, $2, $3, $4)
            RETURNING id, source, event_type, "timestamp", properties, received_at
            "#,
        )
        .bind(source)
        .bind(&event.event_type)
        .bind(timestamp)
        .bind(&event.properties)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    async fn query_events(&self, filter: EventFilter) -> Result<Vec<Event>> {
        let rows = sqlx::query_as::<_, Event>(
            r#"
            SELECT id, source, event_type, "timestamp", properties, received_at
            FROM events
            WHERE ($1::text IS NULL OR event_type = $1)
              AND ($2::text IS NULL OR source = $2)
              AND ($3::timestamptz IS NULL OR "timestamp" >= $3)
              AND ($4::timestamptz IS NULL OR "timestamp" <= $4)
            ORDER BY "timestamp" DESC
            LIMIT $5
            "#,
        )
        .bind(&filter.event_type)
        .bind(&filter.source)
        .bind(filter.from)
        .bind(filter.to)
        .bind(filter.limit.clamp(1, MAX_LIMIT))
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }
}
