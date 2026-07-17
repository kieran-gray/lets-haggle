use serde::{Deserialize, Serialize};
use uuid::Uuid;

const STRIPE_CATALOG_PRODUCT_NAMESPACE: Uuid =
    Uuid::from_u128(0x31d7d335_b828_4cef_aec3_635c14e95973);
const STRIPE_CATALOG_PRICE_NAMESPACE: Uuid =
    Uuid::from_u128(0x97fe18e5_ed29_4ce1_9c93_7426bd33108f);

pub fn stripe_catalog_product_id(stripe_connection_id: Uuid, stripe_product_id: &str) -> Uuid {
    Uuid::new_v5(
        &STRIPE_CATALOG_PRODUCT_NAMESPACE,
        format!("{stripe_connection_id}:{stripe_product_id}").as_bytes(),
    )
}

pub fn stripe_catalog_price_id(stripe_connection_id: Uuid, stripe_price_id: &str) -> Uuid {
    Uuid::new_v5(
        &STRIPE_CATALOG_PRICE_NAMESPACE,
        format!("{stripe_connection_id}:{stripe_price_id}").as_bytes(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StripeCatalogState {
    Syncing,
    Ready,
    Attention,
}

impl StripeCatalogState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Syncing => "syncing",
            Self::Ready => "ready",
            Self::Attention => "attention",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "syncing" => Some(Self::Syncing),
            "ready" => Some(Self::Ready),
            "attention" => Some(Self::Attention),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StripeCatalogProduct {
    pub catalog_product_id: Uuid,
    pub stripe_product_id: String,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StripeCatalogPrice {
    pub catalog_price_id: Uuid,
    pub catalog_product_id: Uuid,
    pub stripe_price_id: String,
    pub stripe_product_id: String,
    pub active: bool,
    pub currency: String,
    pub unit_amount: Option<i64>,
    pub price_type: String,
    pub recurring_interval: Option<String>,
    pub recurring_interval_count: Option<u32>,
    pub tax_behavior: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_catalog_ids_are_stable_and_connection_scoped() {
        let first_connection = Uuid::now_v7();
        let second_connection = Uuid::now_v7();

        assert_eq!(
            stripe_catalog_price_id(first_connection, "price_123"),
            stripe_catalog_price_id(first_connection, "price_123")
        );
        assert_ne!(
            stripe_catalog_product_id(first_connection, "prod_123"),
            stripe_catalog_product_id(second_connection, "prod_123")
        );
    }
}
