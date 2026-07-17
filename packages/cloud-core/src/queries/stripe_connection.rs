use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::routing::DoTarget;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum StripeConnectionQuery {
    ListStripeConnections {
        organisation_id: String,
    },
    GetStripeConnection {
        organisation_id: String,
        stripe_connection_id: Uuid,
    },
    ResolveStripeConnectionForIntegration {
        organisation_id: String,
        stripe_connection_id: Uuid,
    },
}

impl StripeConnectionQuery {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::ListStripeConnections { organisation_id }
            | Self::GetStripeConnection {
                organisation_id, ..
            }
            | Self::ResolveStripeConnectionForIntegration {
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
