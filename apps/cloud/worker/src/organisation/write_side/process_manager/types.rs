use std::fmt::{Display, Formatter, Result};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IdempotencyKey(pub String);

impl IdempotencyKey {
    pub fn for_command(aggregate_id: &str, event_sequence: i64, command_type: &str) -> Self {
        Self(format!(
            "{aggregate_id}:{event_sequence}:cmd:{command_type}"
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectStatus {
    Pending,
    Dispatched,
    Completed,
    Failed,
}

impl Display for EffectStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            EffectStatus::Pending => write!(f, "PENDING"),
            EffectStatus::Dispatched => write!(f, "DISPATCHED"),
            EffectStatus::Completed => write!(f, "COMPLETED"),
            EffectStatus::Failed => write!(f, "FAILED"),
        }
    }
}
