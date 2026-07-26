pub mod http;

use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

use crate::storage::Storage;

#[async_trait]
#[allow(dead_code)]
pub trait IngestSource {
    async fn run(self, storage: Arc<dyn Storage>) -> Result<()>;
}
