use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use axum::{
    Json,
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, StatusCode, header::RETRY_AFTER},
    middleware::Next,
    response::{IntoResponse, Response},
};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::time::Duration;
use uuid::Uuid;

use crate::AppState;

const VERIFY_QUEUE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
}

pub fn create_jwt(secret: &str, user_id: Uuid) -> anyhow::Result<String> {
    let exp = (chrono::Utc::now() + chrono::Duration::hours(12)).timestamp() as usize;
    let claims = Claims {
        sub: user_id.to_string(),
        exp,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes())?,
    )?;
    Ok(token)
}

pub fn create_dummy_hash() -> anyhow::Result<String> {
    let hash = Argon2::default()
        .hash_password(Uuid::new_v4().as_bytes())
        .map_err(|e| anyhow::anyhow!("hashing failed: {e}"))?;
    Ok(hash.to_string())
}

pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, Response> {
    let client_ip = state.login_guard.client_ip(peer, &headers);
    if let Err(wait) = state.login_guard.check(client_ip) {
        tracing::warn!(%client_ip, "login rate limit exceeded");
        let retry_after = wait.as_secs() + 1;
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            [(RETRY_AFTER, retry_after.to_string())],
        )
            .into_response());
    }

    authenticate(&state, req)
        .await
        .map_err(IntoResponse::into_response)
}

async fn authenticate(
    state: &AppState,
    req: LoginRequest,
) -> Result<Json<LoginResponse>, StatusCode> {
    let row: Option<(Uuid, String)> =
        sqlx::query_as("SELECT id, password_hash FROM admin_users WHERE username = $1")
            .bind(&req.username)
            .fetch_optional(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let (user_id, password_hash) = match row {
        Some((id, hash)) => (Some(id), hash),
        None => (None, state.login_guard.dummy_hash.clone()),
    };

    let password_ok = {
        let _permit = tokio::time::timeout(
            VERIFY_QUEUE_TIMEOUT,
            state.login_guard.verifications.acquire(),
        )
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        tokio::task::spawn_blocking(move || verify_password(&req.password, &password_hash))
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)??
    };

    let user_id = user_id
        .filter(|_| password_ok)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token =
        create_jwt(&state.jwt_secret, user_id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LoginResponse { token }))
}

fn verify_password(password: &str, hash: &str) -> Result<bool, StatusCode> {
    let parsed_hash = PasswordHash::new(hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

pub async fn require_session(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let key = DecodingKey::from_secret(state.jwt_secret.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let data = decode::<Claims>(token, &key, &Validation::default())
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    request.extensions_mut().insert(data.claims);
    Ok(next.run(request).await)
}
