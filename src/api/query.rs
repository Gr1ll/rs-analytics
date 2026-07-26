use axum::{Json, extract::State, http::StatusCode};

use crate::AppState;
use crate::analysis::{AnalysisResult, Analyzer, aggregate::BasicAggregator};
use crate::model::{Event, EventFilter};

pub async fn list_events(
    State(state): State<AppState>,
    axum::extract::Query(filter): axum::extract::Query<EventFilter>,
) -> Result<Json<Vec<Event>>, StatusCode> {
    let events = state
        .storage
        .query_events(filter)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(events))
}

pub async fn analytics_summary(
    State(state): State<AppState>,
    axum::extract::Query(filter): axum::extract::Query<EventFilter>,
) -> Result<Json<AnalysisResult>, StatusCode> {
    let events = state
        .storage
        .query_events(filter)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let result = BasicAggregator.analyze(&events);
    Ok(Json(result))
}
