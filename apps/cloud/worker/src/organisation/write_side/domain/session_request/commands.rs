use lets_haggle_cloud_core::{HaggleSessionSummary, SessionInitialization};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum SessionRequestDomainCommand {
    Request {
        aggregate_id: Uuid,
        request_id: String,
        initialization: Box<SessionInitialization>,
    },
    ConfirmInitialized {
        aggregate_id: Uuid,
        session_id: String,
        session_version: u64,
        initialized_at: String,
    },
    RecordSummary {
        aggregate_id: Uuid,
        summary: HaggleSessionSummary,
    },
}

impl SessionRequestDomainCommand {
    pub fn aggregate_id(&self) -> Uuid {
        match self {
            Self::Request { aggregate_id, .. }
            | Self::ConfirmInitialized { aggregate_id, .. }
            | Self::RecordSummary { aggregate_id, .. } => *aggregate_id,
        }
    }
}
