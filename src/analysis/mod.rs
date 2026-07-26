pub mod aggregate;

use crate::model::Event;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct AnalysisResult {
    pub total_events: usize,
    pub counts_by_event_type: Vec<EventTypeCount>,
    pub counts_by_hour: Vec<HourBucket>,
}

#[derive(Debug, Serialize)]
pub struct EventTypeCount {
    pub event_type: String,
    pub count: usize,
}

#[derive(Debug, Serialize)]
pub struct HourBucket {
    pub hour: chrono::DateTime<chrono::Utc>,
    pub count: usize,
}

pub trait Analyzer {
    fn analyze(&self, events: &[Event]) -> AnalysisResult;
}
