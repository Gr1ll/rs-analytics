pub mod query;

use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use crate::auth::{api_key::require_api_key, session};
use crate::ingest::http::ingest_event;
use crate::AppState;

pub fn build_router(state: AppState) -> Router {
    let ingest_routes = Router::new()
        .route("/events", post(ingest_event))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_api_key,
        ));

    let query_routes = Router::new()
        .route("/api/events", get(query::list_events))
        .route("/api/analytics/summary", get(query::analytics_summary))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            session::require_session,
        ));

    let auth_routes = Router::new().route("/auth/login", post(session::login));

    Router::new()
        .merge(ingest_routes)
        .merge(query_routes)
        .merge(auth_routes)
        .with_state(state)
}
