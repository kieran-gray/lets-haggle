use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IdempotencyKey(pub String);

impl IdempotencyKey {
    pub fn for_effect(aggregate_id: &str, event_sequence: i64, effect_type: &str) -> Self {
        Self(format!(
            "{aggregate_id}:{event_sequence}:effect:{effect_type}"
        ))
    }
}
