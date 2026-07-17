use anyhow::{Context, Result, anyhow};
use serde::Deserialize;
use worker::SqlStorage;

use super::Effect;

#[derive(Debug, Clone, Deserialize)]
pub struct EffectRecord {
    pub effect_id: String,
    pub effect_payload: String,
    pub attempts: i64,
}

pub struct EffectLedger {
    sql: SqlStorage,
}

impl EffectLedger {
    pub fn create(sql: SqlStorage) -> Self {
        Self { sql }
    }

    pub fn init_schema(&self) -> Result<()> {
        self.sql
            .exec(
                "CREATE TABLE IF NOT EXISTS process_manager_state (
                    id INTEGER PRIMARY KEY,
                    last_processed_sequence INTEGER NOT NULL DEFAULT 0,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
                )",
                None,
            )
            .context("Failed to create process_manager_state table")?;
        self.sql
            .exec(
                "CREATE TABLE IF NOT EXISTS pending_effects (
                    effect_id TEXT PRIMARY KEY,
                    event_sequence INTEGER NOT NULL,
                    effect_type TEXT NOT NULL,
                    effect_payload TEXT NOT NULL,
                    idempotency_key TEXT NOT NULL UNIQUE,
                    status TEXT NOT NULL DEFAULT 'PENDING',
                    attempts INTEGER NOT NULL DEFAULT 0,
                    last_attempt_at DATETIME,
                    last_error TEXT,
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
                )",
                None,
            )
            .context("Failed to create pending_effects table")?;
        self.sql
            .exec(
                "CREATE INDEX IF NOT EXISTS idx_pending_effects_status
                 ON pending_effects(status)",
                None,
            )
            .context("Failed to create index on pending_effects")?;
        Ok(())
    }

    pub fn get_last_processed_sequence(&self) -> Result<i64> {
        #[derive(Deserialize)]
        struct Row {
            last_processed_sequence: Option<i64>,
        }

        let row = self
            .sql
            .exec(
                "SELECT last_processed_sequence FROM process_manager_state WHERE id = 1",
                None,
            )
            .context("Failed to get last processed sequence")?
            .to_array::<Row>()?
            .into_iter()
            .next();
        Ok(row.and_then(|row| row.last_processed_sequence).unwrap_or(0))
    }

    pub fn persist_effects(&self, effects: &[(Effect, i64)], final_sequence: i64) -> Result<()> {
        for (effect, sequence) in effects {
            let payload =
                serde_json::to_string(effect).context("Failed to serialize session effect")?;
            self.sql
                .exec(
                    "INSERT OR IGNORE INTO pending_effects
                     (effect_id, event_sequence, effect_type, effect_payload, idempotency_key)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    Some(vec![
                        effect.idempotency_key().0.clone().into(),
                        (*sequence).into(),
                        effect.effect_type().into(),
                        payload.into(),
                        effect.idempotency_key().0.clone().into(),
                    ]),
                )
                .context("Failed to persist session effect")?;
        }
        self.sql
            .exec(
                "INSERT INTO process_manager_state (id, last_processed_sequence)
                 VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET
                    last_processed_sequence = ?1,
                    updated_at = CURRENT_TIMESTAMP",
                Some(vec![final_sequence.into()]),
            )
            .context("Failed to update session process-manager checkpoint")?;
        Ok(())
    }

    pub fn get_pending_effects(&self, max_attempts: i64) -> Result<Vec<EffectRecord>> {
        self.sql
            .exec(
                "SELECT effect_id, effect_payload, attempts
                 FROM pending_effects
                 WHERE status IN ('PENDING', 'DISPATCHED')
                   AND attempts < ?1
                 ORDER BY event_sequence ASC, created_at ASC",
                Some(vec![max_attempts.into()]),
            )
            .context("Failed to query pending session effects")?
            .to_array()
            .context("Failed to decode pending session effects")
    }

    pub fn mark_dispatched(&self, effect_id: &str) -> Result<()> {
        self.sql
            .exec(
                "UPDATE pending_effects
                 SET status = 'DISPATCHED',
                     attempts = attempts + 1,
                     last_attempt_at = CURRENT_TIMESTAMP
                 WHERE effect_id = ?1",
                Some(vec![effect_id.into()]),
            )
            .context("Failed to mark session effect as dispatched")?;
        Ok(())
    }

    pub fn mark_completed(&self, effect_id: &str) -> Result<()> {
        self.sql
            .exec(
                "UPDATE pending_effects SET status = 'COMPLETED' WHERE effect_id = ?1",
                Some(vec![effect_id.into()]),
            )
            .context("Failed to mark session effect as completed")?;
        Ok(())
    }

    pub fn mark_failed(&self, effect_id: &str, error: &str, exhausted: bool) -> Result<()> {
        let status = if exhausted { "FAILED" } else { "DISPATCHED" };
        self.sql
            .exec(
                "UPDATE pending_effects
                 SET status = ?1, last_error = ?2
                 WHERE effect_id = ?3",
                Some(vec![status.into(), error.into(), effect_id.into()]),
            )
            .context("Failed to mark session effect as failed")?;
        Ok(())
    }

    pub fn has_pending_effects(&self, max_attempts: i64) -> Result<bool> {
        #[derive(Deserialize)]
        struct CountResult {
            count: i64,
        }

        let counts = self
            .sql
            .exec(
                "SELECT COUNT(*) AS count FROM pending_effects
                 WHERE status IN ('PENDING', 'DISPATCHED')
                   AND attempts < ?1",
                Some(vec![max_attempts.into()]),
            )
            .context("Failed to count pending session effects")?
            .to_array::<CountResult>()
            .context("Failed to decode pending session effect count")?;
        match counts.as_slice() {
            [count] => Ok(count.count > 0),
            _ => Err(anyhow!("No pending session effect count returned")),
        }
    }
}
