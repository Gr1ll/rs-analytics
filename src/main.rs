mod analysis;
mod api;
mod auth;
mod config;
mod db;
mod ingest;
mod model;
mod storage;

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Result;
use sqlx::PgPool;
use tracing_subscriber::EnvFilter;

use auth::{login_guard::LoginGuard, session::create_dummy_hash};
use config::Config;
use storage::{PostgresStorage, Storage};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub storage: Arc<dyn Storage>,
    pub jwt_secret: String,
    pub login_guard: Arc<LoginGuard>,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env()?;
    let pool = db::connect(&config.database_url).await?;
    let storage: Arc<dyn Storage> = Arc::new(PostgresStorage::new(pool.clone()));

    let state = AppState {
        pool,
        storage,
        jwt_secret: config.jwt_secret,
        login_guard: Arc::new(LoginGuard::new(create_dummy_hash()?, config.trust_proxy)),
    };

    let app = api::build_router(state);

    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!("listening on {}", config.bind_addr);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
