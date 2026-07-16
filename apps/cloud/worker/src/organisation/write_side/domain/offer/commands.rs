use lets_haggle_cloud_core::OfferConfiguration;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OfferCommand {
    Create {
        offer_aggregate_id: Uuid,
        offer_id: String,
        organisation_id: String,
        owner_user_id: String,
        configuration: OfferConfiguration,
    },
    Update {
        offer_aggregate_id: Uuid,
        organisation_id: String,
        offer_id: String,
        expected_config_version: u64,
        configuration: OfferConfiguration,
    },
    Activate {
        offer_aggregate_id: Uuid,
        organisation_id: String,
        offer_id: String,
        expected_config_version: u64,
    },
    Pause {
        offer_aggregate_id: Uuid,
        organisation_id: String,
        offer_id: String,
    },
}

impl OfferCommand {
    pub fn aggregate_id(&self) -> Uuid {
        match self {
            Self::Create {
                offer_aggregate_id, ..
            }
            | Self::Update {
                offer_aggregate_id, ..
            }
            | Self::Activate {
                offer_aggregate_id, ..
            }
            | Self::Pause {
                offer_aggregate_id, ..
            } => *offer_aggregate_id,
        }
    }
}
