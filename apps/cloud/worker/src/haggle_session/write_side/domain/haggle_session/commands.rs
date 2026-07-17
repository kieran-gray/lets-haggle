use lets_haggle_cloud_core::{ParticipantRole, ProposalInput, SessionInitialization};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum HaggleSessionDomainCommand {
    Initialize(Box<SessionInitialization>),
    Counter {
        aggregate_id: Uuid,
        actor: ParticipantRole,
        command_id: String,
        expected_session_version: u64,
        based_on_proposal_version: u64,
        proposal: ProposalInput,
        occurred_at: String,
    },
    Accept {
        aggregate_id: Uuid,
        actor: ParticipantRole,
        command_id: String,
        expected_session_version: u64,
        proposal_version: u64,
        terms_hash: String,
        occurred_at: String,
    },
    Decline {
        aggregate_id: Uuid,
        actor: ParticipantRole,
        command_id: String,
        expected_session_version: u64,
        occurred_at: String,
    },
    ResumeCustomer {
        aggregate_id: Uuid,
        command_id: String,
        resume_secret_hash: String,
        next_token_version: u64,
        occurred_at: String,
    },
    RecordNotification {
        aggregate_id: Uuid,
        command_id: String,
        message_id: String,
        notification_kind: String,
        accepted: bool,
        reason_code: Option<String>,
        occurred_at: String,
    },
    RecordCheckoutPrepared {
        aggregate_id: Uuid,
        command_id: String,
        agreement_version: u64,
        attempt: u32,
        connected_account_id: String,
        stripe_checkout_session_id: String,
        checkout_url: String,
        idempotency_key: String,
        occurred_at: String,
    },
    RecordCheckoutAttention {
        aggregate_id: Uuid,
        command_id: String,
        agreement_version: u64,
        attempt: u32,
        reason_code: String,
        occurred_at: String,
    },
    Expire {
        aggregate_id: Uuid,
        occurred_at: String,
    },
}
