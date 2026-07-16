use std::{slice::from_ref, str::FromStr};

use anyhow::{Context, Result};
use chrono::NaiveDateTime;
use serde::Deserialize;
use worker::{SqlStorage, SqlStorageValue};

use lets_haggle_event_sourcing_rs::{CheckpointRepository, CheckpointStatus, ProjectionCheckpoint};

#[derive(Deserialize)]
struct CheckpointRow {
    projector_name: String,
    last_processed_sequence: i64,
    last_processed_at: String,
    updated_at: String,
    status: String,
    error_message: Option<String>,
    error_count: i64,
}

impl CheckpointRow {
    /// Convert the row to a ProjectionCheckpoint, consuming it in the process
    fn take_as_checkpoint(self) -> Result<ProjectionCheckpoint> {
        let last_processed_at =
            NaiveDateTime::parse_from_str(&self.last_processed_at, "%Y-%m-%d %H:%M:%S")
                .context("Failed to parse last_processed_at timestamp")?
                .and_utc();

        let updated_at = NaiveDateTime::parse_from_str(&self.updated_at, "%Y-%m-%d %H:%M:%S")
            .context("Failed to parse updated_at timestamp")?
            .and_utc();

        Ok(ProjectionCheckpoint {
            projector_name: self.projector_name,
            last_processed_sequence: self.last_processed_sequence,
            last_processed_at,
            updated_at,
            status: CheckpointStatus::from_str(&self.status)?,
            error_message: self.error_message,
            error_count: self.error_count,
        })
    }
}

pub struct SqlCheckpointRepository {
    sql: SqlStorage,
}

impl SqlCheckpointRepository {
    pub fn create(sql: SqlStorage) -> Self {
        Self { sql }
    }
}

impl CheckpointRepository for SqlCheckpointRepository {
    fn init_schema(&self) -> Result<()> {
        self.sql
            .exec(
                "CREATE TABLE IF NOT EXISTS projection_checkpoints (
                    projector_name TEXT PRIMARY KEY,
                    last_processed_sequence INTEGER NOT NULL DEFAULT 0,
                    last_processed_at DATETIME NOT NULL,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
                    status TEXT NOT NULL DEFAULT 'healthy',
                    error_message TEXT,
                    error_count INTEGER NOT NULL DEFAULT 0
                )",
                None,
            )
            .context("Failed to create projection_checkpoints table")?;

        Ok(())
    }

    fn get_checkpoint(&self, projector_name: &str) -> Result<Option<ProjectionCheckpoint>> {
        let rows: Vec<CheckpointRow> = self
            .sql
            .exec(
                "SELECT * FROM projection_checkpoints WHERE projector_name = ?1",
                Some(vec![projector_name.into()]),
            )
            .context("Failed in checkpoint query")?
            .to_array()
            .context("Failed to get checkpoints")?;

        match rows.into_iter().next() {
            Some(row) => Ok(Some(row.take_as_checkpoint()?)),
            _ => Ok(None),
        }
    }

    fn update_checkpoint(&self, checkpoint: &ProjectionCheckpoint) -> Result<()> {
        self.update_checkpoints(from_ref(checkpoint))
    }

    fn update_checkpoints(&self, checkpoints: &[ProjectionCheckpoint]) -> Result<()> {
        if checkpoints.is_empty() {
            return Ok(());
        }

        let mut bindings = Vec::with_capacity(checkpoints.len() * 6);
        let values = checkpoints
            .iter()
            .enumerate()
            .map(|(index, checkpoint)| {
                let offset = index * 6;
                bindings.extend([
                    SqlStorageValue::String(checkpoint.projector_name.clone()),
                    SqlStorageValue::Integer(checkpoint.last_processed_sequence),
                    SqlStorageValue::String(
                        checkpoint
                            .last_processed_at
                            .format("%Y-%m-%d %H:%M:%S")
                            .to_string(),
                    ),
                    SqlStorageValue::String(checkpoint.status.as_str().to_string()),
                    checkpoint.error_message.clone().into(),
                    SqlStorageValue::Integer(checkpoint.error_count),
                ]);
                format!(
                    "(?{}, ?{}, ?{}, CURRENT_TIMESTAMP, ?{}, ?{}, ?{})",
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

        self.sql
            .exec(
                &format!(
                    "INSERT INTO projection_checkpoints (
                        projector_name,
                        last_processed_sequence,
                        last_processed_at,
                        updated_at,
                        status,
                        error_message,
                        error_count
                    ) VALUES {values}
                    ON CONFLICT(projector_name) DO UPDATE SET
                        last_processed_sequence = excluded.last_processed_sequence,
                        last_processed_at = excluded.last_processed_at,
                        updated_at = CURRENT_TIMESTAMP,
                        status = excluded.status,
                        error_message = excluded.error_message,
                        error_count = excluded.error_count"
                ),
                Some(bindings),
            )
            .context("Failed to update checkpoints")?;

        Ok(())
    }

    fn reset_checkpoint(&self, projector_name: &str) -> Result<()> {
        self.sql
            .exec(
                "DELETE FROM projection_checkpoints WHERE projector_name = ?1",
                Some(vec![projector_name.into()]),
            )
            .context("Failed to reset checkpoint")?;

        Ok(())
    }

    fn get_all_checkpoints(&self) -> Result<Vec<ProjectionCheckpoint>> {
        let rows: Vec<CheckpointRow> = self
            .sql
            .exec(
                "SELECT * FROM projection_checkpoints ORDER BY projector_name",
                None,
            )
            .context("Failed to get all checkpoints")?
            .to_array()
            .context("Failed to deserialize checkpoint rows")?;

        rows.into_iter()
            .map(CheckpointRow::take_as_checkpoint)
            .collect()
    }
}
