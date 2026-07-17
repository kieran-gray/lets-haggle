use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{StripeCatalogPrice, StripeCatalogProduct, routing::DoTarget};

const STRIPE_CATALOG_NAMESPACE: Uuid = Uuid::from_u128(0x4950_bbb4_ee3f_4bc0_815f_e2d3_a02f_98de);

pub fn stripe_catalog_aggregate_id(stripe_connection_id: Uuid) -> Uuid {
    Uuid::new_v5(&STRIPE_CATALOG_NAMESPACE, stripe_connection_id.as_bytes())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum StripeCatalogCommand {
    RequestStripeCatalogSync {
        organisation_id: String,
        stripe_connection_id: Uuid,
    },
    RecordStripeCatalogSyncSucceeded {
        organisation_id: String,
        stripe_catalog_id: Uuid,
        sync_id: Uuid,
        products: Vec<StripeCatalogProduct>,
        prices: Vec<StripeCatalogPrice>,
    },
    RecordStripeCatalogSyncFailed {
        organisation_id: String,
        stripe_catalog_id: Uuid,
        sync_id: Uuid,
        error_code: String,
    },
}

impl StripeCatalogCommand {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::RequestStripeCatalogSync {
                organisation_id, ..
            }
            | Self::RecordStripeCatalogSyncSucceeded {
                organisation_id, ..
            }
            | Self::RecordStripeCatalogSyncFailed {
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
pub struct StripeCatalogCommandResult {
    pub stripe_catalog_id: Uuid,
    pub sync_id: Uuid,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_ids_are_stable_for_a_connection() {
        let connection = Uuid::now_v7();
        assert_eq!(
            stripe_catalog_aggregate_id(connection),
            stripe_catalog_aggregate_id(connection)
        );
        assert_ne!(
            stripe_catalog_aggregate_id(connection),
            stripe_catalog_aggregate_id(Uuid::now_v7())
        );
    }
}
