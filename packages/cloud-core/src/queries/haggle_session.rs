use serde::{Deserialize, Serialize};

use crate::routing::DoTarget;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum HaggleSessionQuery {
    ListOwnerHaggles {
        organisation_id: String,
    },
    GetOwnerHaggle {
        organisation_id: String,
        session_id: String,
    },
    GetCustomerHaggle {
        organisation_id: String,
        session_id: String,
    },
    GetMerchantAgreement {
        organisation_id: String,
        session_id: String,
        agreement_id: String,
    },
}

impl HaggleSessionQuery {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::ListOwnerHaggles {
                organisation_id, ..
            }
            | Self::GetOwnerHaggle {
                organisation_id, ..
            }
            | Self::GetCustomerHaggle {
                organisation_id, ..
            }
            | Self::GetMerchantAgreement {
                organisation_id, ..
            } => organisation_id.clone(),
        }
    }

    pub fn routing_key(&self) -> String {
        match self {
            Self::ListOwnerHaggles {
                organisation_id, ..
            } => organisation_id.clone(),
            Self::GetOwnerHaggle { session_id, .. }
            | Self::GetCustomerHaggle { session_id, .. }
            | Self::GetMerchantAgreement { session_id, .. } => session_id.clone(),
        }
    }

    pub fn do_target(&self) -> DoTarget {
        match self {
            Self::ListOwnerHaggles { .. } => DoTarget::Org,
            Self::GetOwnerHaggle { .. }
            | Self::GetCustomerHaggle { .. }
            | Self::GetMerchantAgreement { .. } => DoTarget::Session,
        }
    }
}
