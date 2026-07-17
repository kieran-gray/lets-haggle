use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::routing::DoTarget;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum StripeCatalogQuery {
    GetStripeCatalog {
        organisation_id: String,
        stripe_connection_id: Uuid,
    },
}

impl StripeCatalogQuery {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::GetStripeCatalog {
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
