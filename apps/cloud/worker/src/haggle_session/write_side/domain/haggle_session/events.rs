use lets_haggle_cloud_core::{
    Agreement, CheckoutHandoff, HaggleLifecycle, NotificationDeliveryStatus, ParticipantRole,
    Proposal, SessionInitialization,
};
use lets_haggle_event_sourcing_rs::Event;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum HaggleSessionEventKind {
    Initialized,
    CounterProposed {
        proposal: Proposal,
    },
    ProposalAccepted {
        agreement: Agreement,
    },
    Declined {
        by: ParticipantRole,
    },
    CustomerResumed {
        token_version: u64,
    },
    NotificationDeliveryRecorded {
        message_id: String,
        notification_kind: String,
        accepted: bool,
        reason_code: Option<String>,
    },
    CheckoutPrepared {
        stripe_checkout_session_id: String,
        attempt: u32,
    },
    CheckoutAttentionRequired {
        reason_code: String,
        attempt: u32,
    },
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HaggleSessionSnapshot {
    pub aggregate_id: Uuid,
    pub initialization: SessionInitialization,
    pub session_version: u64,
    pub lifecycle: HaggleLifecycle,
    pub turn: Option<ParticipantRole>,
    pub current_proposal: Proposal,
    pub proposal_ledger: Vec<Proposal>,
    pub agreement: Option<Agreement>,
    pub checkout: Option<CheckoutHandoff>,
    pub checkout_attempt: u32,
    pub checkout_connected_account_id: Option<String>,
    pub stripe_checkout_session_id: Option<String>,
    pub checkout_idempotency_key: Option<String>,
    pub customer_notification_status: NotificationDeliveryStatus,
    pub owner_notification_status: NotificationDeliveryStatus,
    pub customer_token_version: u64,
    pub resume_secret_hash: Option<String>,
    pub processed_command_ids: Vec<String>,
    pub last_activity_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HaggleSessionEvent {
    pub aggregate_id: Uuid,
    pub kind: HaggleSessionEventKind,
    pub snapshot: HaggleSessionSnapshot,
}

impl Event for HaggleSessionEvent {
    fn event_type(&self) -> &str {
        match self.kind {
            HaggleSessionEventKind::Initialized => "HaggleSessionInitialized",
            HaggleSessionEventKind::CounterProposed { .. } => "HaggleCounterProposed",
            HaggleSessionEventKind::ProposalAccepted { .. } => "HaggleProposalAccepted",
            HaggleSessionEventKind::Declined { .. } => "HaggleSessionDeclined",
            HaggleSessionEventKind::CustomerResumed { .. } => "HaggleCustomerResumed",
            HaggleSessionEventKind::NotificationDeliveryRecorded { .. } => {
                "HaggleNotificationDeliveryRecorded"
            }
            HaggleSessionEventKind::CheckoutPrepared { .. } => "HaggleCheckoutPrepared",
            HaggleSessionEventKind::CheckoutAttentionRequired { .. } => {
                "HaggleCheckoutAttentionRequired"
            }
            HaggleSessionEventKind::Expired => "HaggleSessionExpired",
        }
    }

    fn aggregate_id(&self) -> String {
        self.aggregate_id.to_string()
    }
}
