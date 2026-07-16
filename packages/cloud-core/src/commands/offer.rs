use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{routing::DoTarget, value_objects::offer::OfferConfiguration};

const OFFER_NAMESPACE: Uuid = Uuid::from_u128(0x2c2af72d_9e7c_4cf3_b449_1f75366c4135);

pub fn offer_aggregate_id(offer_id: &str) -> Uuid {
    Uuid::new_v5(&OFFER_NAMESPACE, offer_id.as_bytes())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum OfferCommand {
    CreateOffer {
        organisation_id: String,
        configuration: OfferConfiguration,
    },
    UpdateOffer {
        organisation_id: String,
        offer_id: String,
        expected_config_version: u64,
        configuration: OfferConfiguration,
    },
    ActivateOffer {
        organisation_id: String,
        offer_id: String,
        expected_config_version: u64,
    },
    PauseOffer {
        organisation_id: String,
        offer_id: String,
    },
}

impl OfferCommand {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::CreateOffer {
                organisation_id, ..
            }
            | Self::UpdateOffer {
                organisation_id, ..
            }
            | Self::ActivateOffer {
                organisation_id, ..
            }
            | Self::PauseOffer {
                organisation_id, ..
            } => organisation_id.clone(),
        }
    }

    pub fn routing_key(&self) -> String {
        self.organisation_id()
    }

    pub fn do_target(&self) -> DoTarget {
        DoTarget::Org
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferCommandResult {
    pub offer_id: String,
}
