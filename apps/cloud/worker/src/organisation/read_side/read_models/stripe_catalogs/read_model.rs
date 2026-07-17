use anyhow::{Context, Result, anyhow};
use chrono::{DateTime, Utc};
use lets_haggle_cloud_core::{
    StripeCatalogPrice, StripeCatalogProduct, StripeCatalogState, StripeEnvironment,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripeCatalogReadModel {
    pub stripe_catalog_id: Uuid,
    pub stripe_connection_id: Uuid,
    pub organisation_id: String,
    pub environment: StripeEnvironment,
    pub stripe_account_id: String,
    pub state: StripeCatalogState,
    pub current_sync_id: Uuid,
    pub products: Vec<StripeCatalogProduct>,
    pub prices: Vec<StripeCatalogPrice>,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub last_error_code: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StripeCatalogSummary {
    pub state: StripeCatalogState,
    pub product_count: usize,
    pub price_count: usize,
    pub eligible_price_count: usize,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub last_error_code: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StripeCatalogOwnerProduct {
    pub catalog_product_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct StripeCatalogOwnerPrice {
    pub catalog_price_id: Uuid,
    pub catalog_product_id: Uuid,
    pub active: bool,
    pub currency: String,
    pub unit_amount: Option<i64>,
    pub price_type: String,
    pub recurring_interval: Option<String>,
    pub recurring_interval_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StripeCatalogOwnerReadModel {
    pub stripe_catalog_id: Uuid,
    pub stripe_connection_id: Uuid,
    pub state: StripeCatalogState,
    pub products: Vec<StripeCatalogOwnerProduct>,
    pub prices: Vec<StripeCatalogOwnerPrice>,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub last_error_code: Option<String>,
}

impl From<&StripeCatalogReadModel> for StripeCatalogOwnerReadModel {
    fn from(model: &StripeCatalogReadModel) -> Self {
        Self {
            stripe_catalog_id: model.stripe_catalog_id,
            stripe_connection_id: model.stripe_connection_id,
            state: model.state,
            products: model
                .products
                .iter()
                .map(|product| StripeCatalogOwnerProduct {
                    catalog_product_id: product.catalog_product_id,
                    name: product.name.clone(),
                    description: product.description.clone(),
                    active: product.active,
                })
                .collect(),
            prices: model
                .prices
                .iter()
                .map(|price| StripeCatalogOwnerPrice {
                    catalog_price_id: price.catalog_price_id,
                    catalog_product_id: price.catalog_product_id,
                    active: price.active,
                    currency: price.currency.clone(),
                    unit_amount: price.unit_amount,
                    price_type: price.price_type.clone(),
                    recurring_interval: price.recurring_interval.clone(),
                    recurring_interval_count: price.recurring_interval_count,
                })
                .collect(),
            last_synced_at: model.last_synced_at,
            last_error_code: model.last_error_code.clone(),
        }
    }
}

impl From<&StripeCatalogReadModel> for StripeCatalogSummary {
    fn from(model: &StripeCatalogReadModel) -> Self {
        Self {
            state: model.state,
            product_count: model.products.len(),
            price_count: model.prices.len(),
            eligible_price_count: model
                .prices
                .iter()
                .filter(|price| {
                    price.active
                        && price.unit_amount.is_some_and(|amount| amount > 0)
                        && model.products.iter().any(|product| {
                            product.catalog_product_id == price.catalog_product_id && product.active
                        })
                        && matches!(
                            (
                                price.price_type.as_str(),
                                price.recurring_interval.as_deref(),
                                price.recurring_interval_count,
                            ),
                            ("one_time", None, None)
                                | ("recurring", Some("month"), Some(1))
                                | ("recurring", Some("year"), Some(1))
                        )
                })
                .count(),
            last_synced_at: model.last_synced_at,
            last_error_code: model.last_error_code.clone(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StripeCatalogRow {
    pub stripe_catalog_id: String,
    pub stripe_connection_id: String,
    pub organisation_id: String,
    pub environment: String,
    pub stripe_account_id: String,
    pub state: String,
    pub current_sync_id: String,
    pub products_json: String,
    pub prices_json: String,
    pub last_synced_at: Option<String>,
    pub last_error_code: Option<String>,
    pub updated_at: String,
}

impl StripeCatalogRow {
    pub fn into_read_model(self) -> Result<StripeCatalogReadModel> {
        Ok(StripeCatalogReadModel {
            stripe_catalog_id: Uuid::parse_str(&self.stripe_catalog_id)
                .context("Invalid Stripe catalog ID")?,
            stripe_connection_id: Uuid::parse_str(&self.stripe_connection_id)
                .context("Invalid Stripe connection ID")?,
            organisation_id: self.organisation_id,
            environment: parse_environment(&self.environment)?,
            stripe_account_id: self.stripe_account_id,
            state: StripeCatalogState::parse(&self.state)
                .ok_or_else(|| anyhow!("Invalid Stripe catalog state"))?,
            current_sync_id: Uuid::parse_str(&self.current_sync_id)
                .context("Invalid Stripe catalog sync ID")?,
            products: serde_json::from_str(&self.products_json)
                .context("Invalid Stripe Product snapshot")?,
            prices: serde_json::from_str(&self.prices_json)
                .context("Invalid Stripe Price snapshot")?,
            last_synced_at: self
                .last_synced_at
                .map(|value| parse_timestamp(&value))
                .transpose()?,
            last_error_code: self.last_error_code,
            updated_at: parse_timestamp(&self.updated_at)?,
        })
    }

    pub fn from_read_model(model: &StripeCatalogReadModel) -> Result<Self> {
        Ok(Self {
            stripe_catalog_id: model.stripe_catalog_id.to_string(),
            stripe_connection_id: model.stripe_connection_id.to_string(),
            organisation_id: model.organisation_id.clone(),
            environment: model.environment.as_str().to_string(),
            stripe_account_id: model.stripe_account_id.clone(),
            state: model.state.as_str().to_string(),
            current_sync_id: model.current_sync_id.to_string(),
            products_json: serde_json::to_string(&model.products)?,
            prices_json: serde_json::to_string(&model.prices)?,
            last_synced_at: model.last_synced_at.map(|value| value.to_rfc3339()),
            last_error_code: model.last_error_code.clone(),
            updated_at: model.updated_at.to_rfc3339(),
        })
    }
}

fn parse_environment(value: &str) -> Result<StripeEnvironment> {
    match value {
        "sandbox" => Ok(StripeEnvironment::Sandbox),
        "live" => Ok(StripeEnvironment::Live),
        _ => Err(anyhow!("Invalid Stripe environment")),
    }
}

fn parse_timestamp(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|timestamp| timestamp.with_timezone(&Utc))
        .map_err(|error| anyhow!("Invalid timestamp: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_counts_only_prices_an_offer_can_use() {
        let active_product_id = Uuid::now_v7();
        let inactive_product_id = Uuid::now_v7();
        let price = |product_id: Uuid,
                     active: bool,
                     amount: Option<i64>,
                     kind: &str,
                     interval: Option<&str>,
                     interval_count: Option<u32>| StripeCatalogPrice {
            catalog_price_id: Uuid::now_v7(),
            catalog_product_id: product_id,
            stripe_price_id: format!("price_{}", Uuid::now_v7()),
            stripe_product_id: format!("prod_{product_id}"),
            active,
            currency: "gbp".to_string(),
            unit_amount: amount,
            price_type: kind.to_string(),
            recurring_interval: interval.map(str::to_string),
            recurring_interval_count: interval_count,
            tax_behavior: None,
        };
        let model = StripeCatalogReadModel {
            stripe_catalog_id: Uuid::now_v7(),
            stripe_connection_id: Uuid::now_v7(),
            organisation_id: "org_1".to_string(),
            environment: StripeEnvironment::Sandbox,
            stripe_account_id: "acct_1".to_string(),
            state: StripeCatalogState::Ready,
            current_sync_id: Uuid::now_v7(),
            products: vec![
                StripeCatalogProduct {
                    catalog_product_id: active_product_id,
                    stripe_product_id: "prod_active".to_string(),
                    name: "Active".to_string(),
                    description: None,
                    active: true,
                },
                StripeCatalogProduct {
                    catalog_product_id: inactive_product_id,
                    stripe_product_id: "prod_inactive".to_string(),
                    name: "Inactive".to_string(),
                    description: None,
                    active: false,
                },
            ],
            prices: vec![
                price(
                    active_product_id,
                    true,
                    Some(1_000),
                    "recurring",
                    Some("month"),
                    Some(1),
                ),
                price(
                    active_product_id,
                    true,
                    Some(1_000),
                    "recurring",
                    Some("month"),
                    Some(2),
                ),
                price(
                    active_product_id,
                    false,
                    Some(1_000),
                    "one_time",
                    None,
                    None,
                ),
                price(active_product_id, true, None, "one_time", None, None),
                price(
                    inactive_product_id,
                    true,
                    Some(1_000),
                    "one_time",
                    None,
                    None,
                ),
            ],
            last_synced_at: Some(Utc::now()),
            last_error_code: None,
            updated_at: Utc::now(),
        };

        let summary = StripeCatalogSummary::from(&model);

        assert_eq!(summary.price_count, 5);
        assert_eq!(summary.eligible_price_count, 1);
    }
}
