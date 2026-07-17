use serde::{Deserialize, Serialize};

use crate::routing::DoTarget;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum OfferQuery {
    ListOffers {
        organisation_id: String,
    },
    GetOffer {
        organisation_id: String,
        offer_id: String,
    },
    GetOfferWorkbench {
        organisation_id: String,
        offer_id: Option<String>,
    },
}

impl OfferQuery {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::ListOffers {
                organisation_id, ..
            }
            | Self::GetOffer {
                organisation_id, ..
            }
            | Self::GetOfferWorkbench {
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
