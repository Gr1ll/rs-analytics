mod analysis;
mod api;
mod auth;
mod config;
mod db;
mod ingest;
mod model;
mod storage;

use std::sync::Arc;

use anyhow::Result;
use sqlx::PgPool;

use config::Config;
use storage::{PostgresStorage, Storage};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub storage: Arc<dyn Storage>,
    pub jwt_secret: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let config = Config::from_env()?;
    let pool = db::connect(&config.database_url).await?;
    let storage: Arc<dyn Storage> = Arc::new(PostgresStorage::new(pool.clone()));

    let state = AppState {
        pool,
        storage,
        jwt_secret: config.jwt_secret,
    };

    let app = api::build_router(state);

    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!("listening on {}", config.bind_addr);
    axum::serve(listener, app).await?;

    Ok(())
}
