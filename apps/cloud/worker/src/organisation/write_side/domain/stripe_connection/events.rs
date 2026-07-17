use lets_haggle_cloud_core::StripeEnvironment;
use lets_haggle_event_sourcing_rs::Event;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StripeConnectionInitiated {
    pub stripe_connection_id: Uuid,
    pub organisation_id: String,
    pub environment: StripeEnvironment,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StripeConnectionActivated {
    pub stripe_connection_id: Uuid,
    pub organisation_id: String,
    pub environment: StripeEnvironment,
    pub provider_config_key: String,
    pub nango_connection_id: String,
    pub stripe_account_id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StripeConnectionAuthFailed {
    pub stripe_connection_id: Uuid,
    pub organisation_id: String,
    pub error_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StripeConnectionDisconnected {
    pub stripe_connection_id: Uuid,
    pub organisation_id: String,
    pub environment: StripeEnvironment,
    pub nango_connection_id: Option<String>,
    pub stripe_account_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", content = "data")]
pub enum StripeConnectionEvent {
    StripeConnectionInitiated(StripeConnectionInitiated),
    StripeConnectionActivated(StripeConnectionActivated),
    StripeConnectionAuthFailed(StripeConnectionAuthFailed),
    StripeConnectionDisconnected(StripeConnectionDisconnected),
}

impl StripeConnectionEvent {
    pub fn stripe_connection_id(&self) -> Uuid {
        match self {
            Self::StripeConnectionInitiated(event) => event.stripe_connection_id,
            Self::StripeConnectionActivated(event) => event.stripe_connection_id,
            Self::StripeConnectionAuthFailed(event) => event.stripe_connection_id,
            Self::StripeConnectionDisconnected(event) => event.stripe_connection_id,
        }
    }
}

impl Event for StripeConnectionEvent {
    fn event_type(&self) -> &str {
        match self {
            Self::StripeConnectionInitiated(_) => "StripeConnectionInitiated",
            Self::StripeConnectionActivated(_) => "StripeConnectionActivated",
            Self::StripeConnectionAuthFailed(_) => "StripeConnectionAuthFailed",
            Self::StripeConnectionDisconnected(_) => "StripeConnectionDisconnected",
        }
    }

    fn aggregate_id(&self) -> String {
        self.stripe_connection_id().to_string()
    }
}
