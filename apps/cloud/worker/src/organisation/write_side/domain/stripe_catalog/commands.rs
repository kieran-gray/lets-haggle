use lets_haggle_cloud_core::{StripeCatalogPrice, StripeCatalogProduct, StripeCatalogSyncJob};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StripeCatalogCommand {
    Request {
        job: StripeCatalogSyncJob,
    },
    Complete {
        organisation_id: String,
        stripe_catalog_id: Uuid,
        sync_id: Uuid,
        products: Vec<StripeCatalogProduct>,
        prices: Vec<StripeCatalogPrice>,
    },
    Fail {
        organisation_id: String,
        stripe_catalog_id: Uuid,
        sync_id: Uuid,
        error_code: String,
    },
}

impl StripeCatalogCommand {
    pub fn aggregate_id(&self) -> Uuid {
        match self {
            Self::Request { job } => job.stripe_catalog_id,
            Self::Complete {
                stripe_catalog_id, ..
            }
            | Self::Fail {
                stripe_catalog_id, ..
            } => *stripe_catalog_id,
        }
    }
}
