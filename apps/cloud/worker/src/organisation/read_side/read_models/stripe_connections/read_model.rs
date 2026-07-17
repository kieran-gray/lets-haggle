use anyhow::{Context, Result, anyhow};
use chrono::{DateTime, Utc};
use lets_haggle_cloud_core::{StripeConnectionState, StripeEnvironment};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::organisation::{
    read_side::read_models::stripe_catalogs::StripeCatalogSummary,
    write_side::domain::stripe_connection::StripeConnection,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripeConnectionReadModel {
    pub stripe_connection_id: Uuid,
    pub organisation_id: String,
    pub environment: StripeEnvironment,
    pub state: StripeConnectionState,
    #[serde(skip_serializing)]
    pub provider_config_key: Option<String>,
    #[serde(skip_serializing)]
    pub nango_connection_id: Option<String>,
    pub stripe_account_id: Option<String>,
    pub display_name: Option<String>,
    pub last_error_code: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripeConnectionIntegrationReadModel {
    pub stripe_connection_id: Uuid,
    pub organisation_id: String,
    pub environment: StripeEnvironment,
    pub state: StripeConnectionState,
    pub provider_config_key: Option<String>,
    pub nango_connection_id: Option<String>,
    pub stripe_account_id: Option<String>,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StripeConnectionOwnerReadModel {
    #[serde(flatten)]
    pub connection: StripeConnectionReadModel,
    pub catalog: Option<StripeCatalogSummary>,
}

impl From<StripeConnectionReadModel> for StripeConnectionIntegrationReadModel {
    fn from(model: StripeConnectionReadModel) -> Self {
        Self {
            stripe_connection_id: model.stripe_connection_id,
            organisation_id: model.organisation_id,
            environment: model.environment,
            state: model.state,
            provider_config_key: model.provider_config_key,
            nango_connection_id: model.nango_connection_id,
            stripe_account_id: model.stripe_account_id,
            display_name: model.display_name,
        }
    }
}

impl From<&StripeConnection> for StripeConnectionIntegrationReadModel {
    fn from(aggregate: &StripeConnection) -> Self {
        Self {
            stripe_connection_id: aggregate.stripe_connection_id(),
            organisation_id: aggregate.organisation_id().to_string(),
            environment: aggregate.environment(),
            state: aggregate.state(),
            provider_config_key: aggregate.provider_config_key().map(str::to_string),
            nango_connection_id: aggregate.nango_connection_id().map(str::to_string),
            stripe_account_id: aggregate.stripe_account_id().map(str::to_string),
            display_name: aggregate.display_name().map(str::to_string),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StripeConnectionRow {
    pub stripe_connection_id: String,
    pub organisation_id: String,
    pub environment: String,
    pub state: String,
    pub provider_config_key: Option<String>,
    pub nango_connection_id: Option<String>,
    pub stripe_account_id: Option<String>,
    pub display_name: Option<String>,
    pub last_error_code: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl StripeConnectionRow {
    pub fn into_read_model(self) -> Result<StripeConnectionReadModel> {
        Ok(StripeConnectionReadModel {
            stripe_connection_id: Uuid::parse_str(&self.stripe_connection_id)
                .context("Invalid Stripe connection ID")?,
            organisation_id: self.organisation_id,
            environment: parse_environment(&self.environment)?,
            state: StripeConnectionState::parse(&self.state)
                .ok_or_else(|| anyhow!("Invalid Stripe connection state"))?,
            provider_config_key: self.provider_config_key,
            nango_connection_id: self.nango_connection_id,
            stripe_account_id: self.stripe_account_id,
            display_name: self.display_name,
            last_error_code: self.last_error_code,
            created_at: parse_timestamp(&self.created_at)?,
            updated_at: parse_timestamp(&self.updated_at)?,
        })
    }

    pub fn from_read_model(model: &StripeConnectionReadModel) -> Self {
        Self {
            stripe_connection_id: model.stripe_connection_id.to_string(),
            organisation_id: model.organisation_id.clone(),
            environment: model.environment.as_str().to_string(),
            state: model.state.as_str().to_string(),
            provider_config_key: model.provider_config_key.clone(),
            nango_connection_id: model.nango_connection_id.clone(),
            stripe_account_id: model.stripe_account_id.clone(),
            display_name: model.display_name.clone(),
            last_error_code: model.last_error_code.clone(),
            created_at: model.created_at.to_rfc3339(),
            updated_at: model.updated_at.to_rfc3339(),
        }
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
