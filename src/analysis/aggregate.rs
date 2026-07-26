use std::collections::BTreeMap;

use chrono::{DateTime, Timelike, Utc};

use crate::model::Event;

use super::{AnalysisResult, Analyzer, EventTypeCount, HourBucket};

pub struct BasicAggregator;

impl Analyzer for BasicAggregator {
    fn analyze(&self, events: &[Event]) -> AnalysisResult {
        let mut by_type: BTreeMap<String, usize> = BTreeMap::new();
        let mut by_hour: BTreeMap<DateTime<Utc>, usize> = BTreeMap::new();

        for event in events {
            *by_type.entry(event.event_type.clone()).or_insert(0) += 1;

            let hour = event
                .timestamp
                .with_minute(0)
                .and_then(|t| t.with_second(0))
                .and_then(|t| t.with_nanosecond(0))
                .unwrap_or(event.timestamp);
            *by_hour.entry(hour).or_insert(0) += 1;
        }

        AnalysisResult {
            total_events: events.len(),
            counts_by_event_type: by_type
                .into_iter()
                .map(|(event_type, count)| EventTypeCount { event_type, count })
                .collect(),
            counts_by_hour: by_hour
                .into_iter()
                .map(|(hour, count)| HourBucket { hour, count })
                .collect(),
        }
    }
}
