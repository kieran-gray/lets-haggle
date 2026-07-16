use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{HaggleSessionSummary, routing::DoTarget};

const SESSION_REQUEST_NAMESPACE: Uuid = Uuid::from_u128(0x94fb05e9_8278_4e64_a638_2b8fd5759911);

pub fn session_request_aggregate_id(session_id: &str) -> Uuid {
    Uuid::new_v5(&SESSION_REQUEST_NAMESPACE, session_id.as_bytes())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum SessionRequestCommand {
    RequestHaggleSession {
        organisation_id: String,
        request_id: String,
        offer_id: String,
        expected_config_version: u64,
        origin: String,
        session_id: String,
        customer_participant_id: String,
        customer_contact_email_ciphertext: String,
        customer_contact_display: String,
        customer_email_hmac: String,
        customer_resume_secret_ciphertext: String,
        customer_resume_secret_hash: String,
    },
    ConfirmHaggleSessionInitialized {
        organisation_id: String,
        session_id: String,
        session_version: u64,
        initialized_at: String,
    },
    RecordHaggleSessionSummary {
        organisation_id: String,
        summary: HaggleSessionSummary,
    },
}

impl SessionRequestCommand {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::RequestHaggleSession {
                organisation_id, ..
            }
            | Self::ConfirmHaggleSessionInitialized {
                organisation_id, ..
            }
            | Self::RecordHaggleSessionSummary {
                organisation_id, ..
            } => organisation_id.clone(),
        }
    }

    pub fn routing_key(&self) -> String {
        self.organisation_id()
    }

    pub fn do_target(&self) -> DoTarget {
        DoTarget::Org
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRequestResult {
    pub session_id: String,
    pub customer_participant_id: String,
}
