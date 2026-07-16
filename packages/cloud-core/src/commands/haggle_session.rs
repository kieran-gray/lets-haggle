use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{ProposalInput, routing::DoTarget};

const HAGGLE_SESSION_NAMESPACE: Uuid = Uuid::from_u128(0x8cbf936d_e847_440c_913b_a1c9fccda15c);

pub fn haggle_session_aggregate_id(session_id: &str) -> Uuid {
    Uuid::new_v5(&HAGGLE_SESSION_NAMESPACE, session_id.as_bytes())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum HaggleSessionCommand {
    MakeCounterProposal {
        organisation_id: String,
        session_id: String,
        command_id: String,
        expected_session_version: u64,
        based_on_proposal_version: u64,
        proposal: ProposalInput,
    },
    AcceptProposal {
        organisation_id: String,
        session_id: String,
        command_id: String,
        expected_session_version: u64,
        proposal_version: u64,
        terms_hash: String,
    },
    DeclineHaggleSession {
        organisation_id: String,
        session_id: String,
        command_id: String,
        expected_session_version: u64,
    },
    ResumeCustomerSession {
        organisation_id: String,
        session_id: String,
        command_id: String,
        resume_secret_hash: String,
        next_token_version: u64,
    },
    RecordNotificationDelivery {
        organisation_id: String,
        session_id: String,
        command_id: String,
        message_id: String,
        notification_kind: String,
        accepted: bool,
        reason_code: Option<String>,
    },
    RecordCheckoutPrepared {
        organisation_id: String,
        session_id: String,
        command_id: String,
        agreement_version: u64,
        attempt: u32,
        connected_account_id: String,
        stripe_checkout_session_id: String,
        checkout_url: String,
        idempotency_key: String,
    },
    RecordCheckoutAttention {
        organisation_id: String,
        session_id: String,
        command_id: String,
        agreement_version: u64,
        attempt: u32,
        reason_code: String,
    },
}

impl HaggleSessionCommand {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::MakeCounterProposal {
                organisation_id, ..
            }
            | Self::AcceptProposal {
                organisation_id, ..
            }
            | Self::DeclineHaggleSession {
                organisation_id, ..
            }
            | Self::ResumeCustomerSession {
                organisation_id, ..
            }
            | Self::RecordNotificationDelivery {
                organisation_id, ..
            }
            | Self::RecordCheckoutPrepared {
                organisation_id, ..
            }
            | Self::RecordCheckoutAttention {
                organisation_id, ..
            } => organisation_id.clone(),
        }
    }

    pub fn routing_key(&self) -> String {
        match self {
            Self::MakeCounterProposal { session_id, .. }
            | Self::AcceptProposal { session_id, .. }
            | Self::DeclineHaggleSession { session_id, .. }
            | Self::ResumeCustomerSession { session_id, .. }
            | Self::RecordNotificationDelivery { session_id, .. }
            | Self::RecordCheckoutPrepared { session_id, .. }
            | Self::RecordCheckoutAttention { session_id, .. } => session_id.clone(),
        }
    }

    pub fn do_target(&self) -> DoTarget {
        DoTarget::Session
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeCustomerSessionResult {
    pub session_id: String,
    pub organisation_id: String,
    pub customer_participant_id: String,
    pub token_version: u64,
}
