use axum::{Json, extract::State, http::StatusCode};

use crate::AppState;
use crate::model::{Event, NewEvent};

pub async fn ingest_event(
    State(state): State<AppState>,
    Json(new_event): Json<NewEvent>,
) -> Result<Json<Event>, StatusCode> {
    let event = state
        .storage
        .insert_event("http", new_event)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(event))
}
