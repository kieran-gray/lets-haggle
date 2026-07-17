use lets_haggle_cloud_core::{ApiCommand, CommerceQueueMessage, NotificationQueueMessage};
use serde::{Deserialize, Serialize};

use super::IdempotencyKey;

#[derive(Clone, Serialize, Deserialize)]
pub enum Effect {
    CallOrganisation {
        organisation_id: String,
        command: Box<ApiCommand>,
        idempotency_key: IdempotencyKey,
    },
    SendNotification {
        message: NotificationQueueMessage,
        idempotency_key: IdempotencyKey,
    },
    SendCommerce {
        message: CommerceQueueMessage,
        idempotency_key: IdempotencyKey,
    },
}

impl Effect {
    pub fn idempotency_key(&self) -> &IdempotencyKey {
        match self {
            Self::CallOrganisation {
                idempotency_key, ..
            }
            | Self::SendNotification {
                idempotency_key, ..
            }
            | Self::SendCommerce {
                idempotency_key, ..
            } => idempotency_key,
        }
    }

    pub fn effect_type(&self) -> &'static str {
        match self {
            Self::CallOrganisation { .. } => "ORGANISATION_COMMAND",
            Self::SendNotification { .. } => "NOTIFICATION_QUEUE",
            Self::SendCommerce { .. } => "COMMERCE_QUEUE",
        }
    }
}
