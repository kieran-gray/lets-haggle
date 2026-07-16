use lets_haggle_cloud_core::SessionInitialization;
use serde::{Deserialize, Serialize};

use crate::organisation::write_side::process_manager::IdempotencyKey;

#[derive(Clone, Serialize, Deserialize)]
pub enum Effect {
    InitializeHaggleSession {
        initialization: Box<SessionInitialization>,
        idempotency_key: IdempotencyKey,
    },
}

impl Effect {
    pub fn idempotency_key(&self) -> &IdempotencyKey {
        match self {
            Self::InitializeHaggleSession {
                idempotency_key, ..
            } => idempotency_key,
        }
    }

    pub fn effect_type(&self) -> &'static str {
        "COMMAND"
    }
}
