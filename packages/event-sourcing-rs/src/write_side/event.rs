use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt::Debug;

use crate::StoredEventRow;

pub trait Event: Debug + Clone + Serialize + for<'de> Deserialize<'de> + Send + Sync {
    fn event_type(&self) -> &str;
    fn aggregate_id(&self) -> String;
    fn event_version(&self) -> i64 {
        1
    }
}

pub trait EventRowDecode: Sized {
    fn envelope_from_row(row: &StoredEventRow) -> Result<EventEnvelope<Self>>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    pub aggregate_id: String,
    pub sequence: i64,
    pub event_version: i64,
    pub timestamp: DateTime<Utc>,
    pub user_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope<E> {
    pub metadata: EventMetadata,
    pub event: E,
}
