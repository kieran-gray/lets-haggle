use anyhow::{Context, Result, anyhow};
use async_trait::async_trait;
use chrono::NaiveDateTime;
use serde::Deserialize;
use worker::{SqlStorage, SqlStorageValue};

use lets_haggle_event_sourcing_rs::{AppendResult, EventStoreTrait, StoredEvent, StoredEventRow};

#[derive(Deserialize)]
struct SequenceResult {
    sequence: i64,
    created_at: String,
}

#[derive(Deserialize)]
struct CountResult {
    count: i64,
}

pub struct SqlEventStore {
    pub sql: SqlStorage,
}

impl SqlEventStore {
    pub fn create(sql: SqlStorage) -> SqlEventStore {
        Self { sql }
    }
}

#[async_trait(?Send)]
impl EventStoreTrait for SqlEventStore {
    fn init_schema(&self) -> Result<()> {
        self.sql
            .exec(
                "CREATE TABLE IF NOT EXISTS events (
                    sequence INTEGER PRIMARY KEY AUTOINCREMENT,
                    aggregate_id TEXT NOT NULL,
                    aggregate_type TEXT NOT NULL,
                    event_type TEXT NOT NULL,
                    event_data TEXT NOT NULL,
                    event_version INTEGER NOT NULL DEFAULT 1,
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
                    user_id TEXT NOT NULL
                )",
                None,
            )
            .context("Failed to create events table")?;
        self.sql
            .exec(
                "CREATE INDEX IF NOT EXISTS idx_events_stream ON events(aggregate_id, sequence)",
                None,
            )
            .context("Failed to add event stream index")?;
        Ok(())
    }

    fn append_batch(&self, events: Vec<StoredEvent>) -> Result<Vec<AppendResult>> {
        if events.is_empty() {
            return Ok(Vec::new());
        }
        let mut bindings = Vec::with_capacity(events.len() * 6);
        let values = events
            .into_iter()
            .enumerate()
            .map(|(index, event)| {
                let offset = index * 6;
                bindings.extend([
                    SqlStorageValue::String(event.aggregate_id),
                    SqlStorageValue::String(event.aggregate_type),
                    SqlStorageValue::String(event.event_type),
                    SqlStorageValue::Integer(event.event_version),
                    SqlStorageValue::String(event.event_data),
                    SqlStorageValue::String(event.user_id),
                ]);
                format!(
                    "(?{}, ?{}, ?{}, ?{}, ?{}, ?{})",
                    offset + 1,
                    offset + 2,
                    offset + 3,
                    offset + 4,
                    offset + 5,
                    offset + 6
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let mut rows = self
            .sql
            .exec(
                &format!(
                    "INSERT INTO events (
                        aggregate_id,
                        aggregate_type,
                        event_type,
                        event_version,
                        event_data,
                        user_id
                    ) VALUES {values}
                    RETURNING sequence, created_at"
                ),
                Some(bindings),
            )
            .context("Failed to insert event batch into event store")?
            .to_array::<SequenceResult>()
            .context("Failed to parse event batch sequence results")?;
        rows.sort_by_key(|row| row.sequence);
        rows.into_iter()
            .map(|row| {
                let timestamp = NaiveDateTime::parse_from_str(&row.created_at, "%Y-%m-%d %H:%M:%S")
                    .context("Failed to parse created_at timestamp from SQLite")?
                    .and_utc();
                Ok(AppendResult {
                    sequence: row.sequence,
                    timestamp,
                })
            })
            .collect()
    }

    fn load_stream(&self, aggregate_id: &str) -> Result<Vec<StoredEventRow>> {
        let rows: Vec<StoredEventRow> = self
            .sql
            .exec(
                "SELECT * FROM events WHERE aggregate_id = ?1 ORDER BY sequence ASC",
                Some(vec![aggregate_id.into()]),
            )
            .context("Failed to load event stream from store")?
            .to_array()
            .context("Failed to deserialize event rows")?;

        Ok(rows)
    }

    fn load_stream_after(
        &self,
        aggregate_id: &str,
        after_sequence: i64,
    ) -> Result<Vec<StoredEventRow>> {
        let rows: Vec<StoredEventRow> = self
            .sql
            .exec(
                "SELECT * FROM events WHERE aggregate_id = ?1 AND sequence > ?2 ORDER BY sequence ASC",
                Some(vec![aggregate_id.into(), (after_sequence as f64).into()]),
            )
            .context("Failed to load event stream after sequence")?
            .to_array()
            .context("Failed to deserialize event rows")?;

        Ok(rows)
    }

    fn count_stream_after(&self, aggregate_id: &str, after_sequence: i64) -> Result<i64> {
        let rows: Vec<CountResult> = self
            .sql
            .exec(
                "SELECT COUNT(*) AS count FROM events WHERE aggregate_id = ?1 AND sequence > ?2",
                Some(vec![aggregate_id.into(), (after_sequence as f64).into()]),
            )
            .context("Failed to count event stream after sequence")?
            .to_array()
            .context("Failed to parse event count")?;

        Ok(rows.into_iter().next().map(|r| r.count).unwrap_or(0))
    }

    fn truncate_stream(&self, aggregate_id: &str) -> Result<u64> {
        let removed = self.count_stream_after(aggregate_id, 0)?;
        self.sql
            .exec(
                "DELETE FROM events WHERE aggregate_id = ?1",
                Some(vec![aggregate_id.into()]),
            )
            .context("Failed to truncate event stream")?;
        Ok(removed.max(0) as u64)
    }

    fn events_since(&self, sequence: i64, limit: i64) -> Result<Vec<StoredEventRow>> {
        let rows: Vec<StoredEventRow> = self
            .sql
            .exec(
                "SELECT * FROM events WHERE sequence > ?1 ORDER BY sequence ASC LIMIT ?2",
                Some(vec![(sequence as f64).into(), (limit as f64).into()]),
            )
            .context("Failed to load events since sequence")?
            .to_array()
            .context("Failed to deserialize event rows")?;

        Ok(rows)
    }

    fn max_sequence(&self) -> Result<Option<i64>> {
        #[derive(Deserialize)]
        struct MaxSequenceResult {
            max_seq: Option<i64>,
        }

        let results = self
            .sql
            .exec("SELECT MAX(sequence) as max_seq FROM events", None)
            .context("Failed to query max sequence")?
            .to_array::<MaxSequenceResult>()
            .context("Failed to parse max sequence result")?;

        match results.as_slice() {
            [sequence_result] => Ok(sequence_result.max_seq),
            _ => Err(anyhow!("No max sequence results found")),
        }
    }
}
