use lets_haggle_cloud_core::{StripeCatalogPrice, StripeCatalogProduct, StripeCatalogSyncJob};
use lets_haggle_event_sourcing_rs::Event;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StripeCatalogSyncRequested {
    pub job: StripeCatalogSyncJob,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StripeCatalogSyncSucceeded {
    pub organisation_id: String,
    pub stripe_catalog_id: Uuid,
    pub stripe_connection_id: Uuid,
    pub sync_id: Uuid,
    pub stripe_account_id: String,
    pub products: Vec<StripeCatalogProduct>,
    pub prices: Vec<StripeCatalogPrice>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StripeCatalogSyncFailed {
    pub organisation_id: String,
    pub stripe_catalog_id: Uuid,
    pub stripe_connection_id: Uuid,
    pub sync_id: Uuid,
    pub error_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", content = "data")]
pub enum StripeCatalogEvent {
    StripeCatalogSyncRequested(StripeCatalogSyncRequested),
    StripeCatalogSyncSucceeded(StripeCatalogSyncSucceeded),
    StripeCatalogSyncFailed(StripeCatalogSyncFailed),
}

impl StripeCatalogEvent {
    pub fn stripe_catalog_id(&self) -> Uuid {
        match self {
            Self::StripeCatalogSyncRequested(event) => event.job.stripe_catalog_id,
            Self::StripeCatalogSyncSucceeded(event) => event.stripe_catalog_id,
            Self::StripeCatalogSyncFailed(event) => event.stripe_catalog_id,
        }
    }
}

impl Event for StripeCatalogEvent {
    fn event_type(&self) -> &str {
        match self {
            Self::StripeCatalogSyncRequested(_) => "StripeCatalogSyncRequested",
            Self::StripeCatalogSyncSucceeded(_) => "StripeCatalogSyncSucceeded",
            Self::StripeCatalogSyncFailed(_) => "StripeCatalogSyncFailed",
        }
    }

    fn aggregate_id(&self) -> String {
        self.stripe_catalog_id().to_string()
    }
}
