use anyhow::{Context, Result, ensure};

const MIN_JWT_SECRET_BYTES: usize = 32;
const PLACEHOLDER_JWT_SECRET: &str = "change-me-to-a-long-random-secret";

pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub jwt_secret: String,
    pub trust_proxy: bool,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let jwt_secret = std::env::var("JWT_SECRET").context("JWT_SECRET must be set")?;
        validate_jwt_secret(&jwt_secret)?;

        Ok(Self {
            database_url: std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?,
            bind_addr: std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
            jwt_secret,
            trust_proxy: match std::env::var("TRUST_PROXY") {
                Ok(v) => v.parse().context("TRUST_PROXY must be true or false")?,
                Err(_) => false,
            },
        })
    }
}

fn validate_jwt_secret(secret: &str) -> Result<()> {
    ensure!(
        secret != PLACEHOLDER_JWT_SECRET,
        "JWT_SECRET is still the example value; generate one with `openssl rand -hex 32`"
    );
    ensure!(
        secret.len() >= MIN_JWT_SECRET_BYTES,
        "JWT_SECRET must be at least {MIN_JWT_SECRET_BYTES} bytes; generate one with `openssl rand -hex 32`"
    );
    Ok(())
}
