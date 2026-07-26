mod postgres;

pub use postgres::PostgresStorage;

use crate::model::{Event, EventFilter, NewEvent};
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait Storage: Send + Sync {
    async fn insert_event(&self, source: &str, event: NewEvent) -> Result<Event>;
    async fn query_events(&self, filter: EventFilter) -> Result<Vec<Event>>;
}
