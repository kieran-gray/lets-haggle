use lets_haggle_cloud_core::{HaggleSessionSummary, SessionInitialization};
use lets_haggle_event_sourcing_rs::Event;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRequested {
    pub aggregate_id: Uuid,
    pub request_id: String,
    pub initialization: SessionInitialization,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionInitializationConfirmed {
    pub aggregate_id: Uuid,
    pub session_id: String,
    pub session_version: u64,
    pub initialized_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSummaryRecorded {
    pub aggregate_id: Uuid,
    pub summary: HaggleSessionSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum SessionRequestEvent {
    SessionRequested(Box<SessionRequested>),
    SessionInitializationConfirmed(SessionInitializationConfirmed),
    SessionSummaryRecorded(SessionSummaryRecorded),
}

impl SessionRequestEvent {
    pub fn aggregate_id(&self) -> Uuid {
        match self {
            Self::SessionRequested(event) => event.aggregate_id,
            Self::SessionInitializationConfirmed(event) => event.aggregate_id,
            Self::SessionSummaryRecorded(event) => event.aggregate_id,
        }
    }
}

impl Event for SessionRequestEvent {
    fn event_type(&self) -> &str {
        match self {
            Self::SessionRequested(_) => "HaggleSessionRequested",
            Self::SessionInitializationConfirmed(_) => "HaggleSessionInitializationConfirmed",
            Self::SessionSummaryRecorded(_) => "HaggleSessionSummaryRecorded",
        }
    }

    fn aggregate_id(&self) -> String {
        self.aggregate_id().to_string()
    }
}
