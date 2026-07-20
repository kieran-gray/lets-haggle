use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredEventRow {
    pub sequence: i64,
    pub aggregate_type: String,
    pub aggregate_id: String,
    pub event_type: String,
    pub event_data: String,
    pub event_version: i64,
    pub created_at: String,
    pub user_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredEvent {
    pub aggregate_type: String,
    pub aggregate_id: String,
    pub event_type: String,
    pub event_data: String,
    pub event_version: i64,
    pub user_id: String,
}

#[derive(Debug, Clone)]
pub struct AppendResult {
    pub sequence: i64,
    pub timestamp: DateTime<Utc>,
}

#[async_trait(?Send)]
pub trait EventStoreTrait: Send + Sync {
    fn init_schema(&self) -> Result<()>;
    fn append_batch(&self, events: Vec<StoredEvent>) -> Result<Vec<AppendResult>>;
    fn load_stream(&self, aggregate_id: &str) -> Result<Vec<StoredEventRow>>;
    fn load_stream_after(
        &self,
        aggregate_id: &str,
        after_sequence: i64,
    ) -> Result<Vec<StoredEventRow>> {
        Ok(self
            .load_stream(aggregate_id)?
            .into_iter()
            .filter(|row| row.sequence > after_sequence)
            .collect())
    }
    fn count_stream_after(&self, aggregate_id: &str, after_sequence: i64) -> Result<i64> {
        Ok(self.load_stream_after(aggregate_id, after_sequence)?.len() as i64)
    }
    fn truncate_stream(&self, aggregate_id: &str) -> Result<u64>;
    fn events_since(&self, sequence: i64, limit: i64) -> Result<Vec<StoredEventRow>>;
    fn max_sequence(&self) -> Result<Option<i64>>;
}
