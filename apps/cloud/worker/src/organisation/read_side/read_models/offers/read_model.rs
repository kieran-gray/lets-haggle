use anyhow::{Context, Result, anyhow};
use chrono::{DateTime, Utc};
use lets_haggle_cloud_core::{OfferConfiguration, OfferLifecycle};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfferReadModel {
    pub offer_aggregate_id: Uuid,
    pub offer_id: String,
    pub organisation_id: String,
    #[serde(skip_serializing)]
    pub owner_user_id: String,
    pub lifecycle: OfferLifecycle,
    pub config_version: u64,
    pub configuration: OfferConfiguration,
    pub baseline_total: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OfferRow {
    pub offer_aggregate_id: String,
    pub offer_id: String,
    pub organisation_id: String,
    pub owner_user_id: String,
    pub lifecycle: String,
    pub config_version: i64,
    pub configuration: String,
    pub baseline_total: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl OfferRow {
    pub fn into_read_model(self) -> Result<OfferReadModel> {
        Ok(OfferReadModel {
            offer_aggregate_id: Uuid::parse_str(&self.offer_aggregate_id)
                .context("Invalid offer aggregate ID")?,
            offer_id: self.offer_id,
            organisation_id: self.organisation_id,
            owner_user_id: self.owner_user_id,
            lifecycle: parse_lifecycle(&self.lifecycle)?,
            config_version: u64::try_from(self.config_version)
                .context("Invalid offer config version")?,
            configuration: serde_json::from_str(&self.configuration)
                .context("Invalid offer configuration")?,
            baseline_total: self.baseline_total,
            created_at: parse_timestamp(&self.created_at)?,
            updated_at: parse_timestamp(&self.updated_at)?,
        })
    }

    pub fn from_read_model(model: &OfferReadModel) -> Result<Self> {
        Ok(Self {
            offer_aggregate_id: model.offer_aggregate_id.to_string(),
            offer_id: model.offer_id.clone(),
            organisation_id: model.organisation_id.clone(),
            owner_user_id: model.owner_user_id.clone(),
            lifecycle: lifecycle_name(model.lifecycle).to_string(),
            config_version: i64::try_from(model.config_version)
                .context("Offer config version exceeds storage range")?,
            configuration: serde_json::to_string(&model.configuration)?,
            baseline_total: model.baseline_total,
            created_at: model.created_at.to_rfc3339(),
            updated_at: model.updated_at.to_rfc3339(),
        })
    }
}

fn lifecycle_name(lifecycle: OfferLifecycle) -> &'static str {
    match lifecycle {
        OfferLifecycle::Draft => "draft",
        OfferLifecycle::Active => "active",
        OfferLifecycle::Paused => "paused",
    }
}

fn parse_lifecycle(value: &str) -> Result<OfferLifecycle> {
    match value {
        "draft" => Ok(OfferLifecycle::Draft),
        "active" => Ok(OfferLifecycle::Active),
        "paused" => Ok(OfferLifecycle::Paused),
        _ => Err(anyhow!("Invalid offer lifecycle")),
    }
}

fn parse_timestamp(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|timestamp| timestamp.with_timezone(&Utc))
        .map_err(|error| anyhow!("Invalid timestamp: {error}"))
}
