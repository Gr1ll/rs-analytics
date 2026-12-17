use anyhow::Result;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use sqlx::PgPool;

pub async fn connect(database_url: &str) -> Result<PgPool> {
    let options: PgConnectOptions = database_url.parse()?;
    if !is_local(options.get_host())
        && !matches!(options.get_ssl_mode(), PgSslMode::VerifyFull)
    {
        tracing::warn!(
            "database connection is not protected against interception; \
             set sslmode=verify-full in DATABASE_URL"
        );
    }

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect_with(options)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

fn is_local(host: &str) -> bool {
    host.starts_with('/') || matches!(host, "localhost" | "127.0.0.1" | "::1" | "[::1]")
}
