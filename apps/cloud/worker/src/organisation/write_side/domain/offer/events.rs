use lets_haggle_cloud_core::OfferConfiguration;
use lets_haggle_event_sourcing_rs::Event;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OfferCreated {
    pub offer_aggregate_id: Uuid,
    pub offer_id: String,
    pub organisation_id: String,
    pub owner_user_id: String,
    pub config_version: u64,
    pub configuration: OfferConfiguration,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OfferConfigurationUpdated {
    pub offer_aggregate_id: Uuid,
    pub offer_id: String,
    pub config_version: u64,
    pub configuration: OfferConfiguration,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OfferActivated {
    pub offer_aggregate_id: Uuid,
    pub offer_id: String,
    pub config_version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OfferPaused {
    pub offer_aggregate_id: Uuid,
    pub offer_id: String,
    pub config_version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", content = "data")]
pub enum OfferEvent {
    OfferCreated(OfferCreated),
    OfferConfigurationUpdated(OfferConfigurationUpdated),
    OfferActivated(OfferActivated),
    OfferPaused(OfferPaused),
}

impl OfferEvent {
    pub fn offer_aggregate_id(&self) -> Uuid {
        match self {
            Self::OfferCreated(event) => event.offer_aggregate_id,
            Self::OfferConfigurationUpdated(event) => event.offer_aggregate_id,
            Self::OfferActivated(event) => event.offer_aggregate_id,
            Self::OfferPaused(event) => event.offer_aggregate_id,
        }
    }

    pub fn offer_id(&self) -> &str {
        match self {
            Self::OfferCreated(event) => &event.offer_id,
            Self::OfferConfigurationUpdated(event) => &event.offer_id,
            Self::OfferActivated(event) => &event.offer_id,
            Self::OfferPaused(event) => &event.offer_id,
        }
    }
}

impl Event for OfferEvent {
    fn event_type(&self) -> &str {
        match self {
            Self::OfferCreated(_) => "OfferCreated",
            Self::OfferConfigurationUpdated(_) => "OfferConfigurationUpdated",
            Self::OfferActivated(_) => "OfferActivated",
            Self::OfferPaused(_) => "OfferPaused",
        }
    }

    fn aggregate_id(&self) -> String {
        self.offer_aggregate_id().to_string()
    }
}
