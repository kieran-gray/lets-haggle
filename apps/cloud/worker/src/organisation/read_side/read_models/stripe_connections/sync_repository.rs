use anyhow::{Context, Result, anyhow};
use worker::SqlStorage;

use super::{
    read_model::{StripeConnectionReadModel, StripeConnectionRow},
    sync_projector::StripeConnectionRepositoryTrait,
};

pub struct SqlStripeConnectionRepository {
    sql: SqlStorage,
}

impl SqlStripeConnectionRepository {
    pub fn create(sql: SqlStorage) -> Self {
        Self { sql }
    }

    pub fn init_schema(&self) -> Result<()> {
        self.sql
            .exec(
                "CREATE TABLE IF NOT EXISTS stripe_connections (
                    stripe_connection_id TEXT PRIMARY KEY,
                    organisation_id TEXT NOT NULL,
                    environment TEXT NOT NULL,
                    state TEXT NOT NULL,
                    provider_config_key TEXT,
                    nango_connection_id TEXT,
                    stripe_account_id TEXT,
                    display_name TEXT,
                    last_error_code TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )",
                None,
            )
            .map_err(|error| anyhow!("Failed to create Stripe connections table: {error}"))?;
        self.sql.exec(
            "CREATE UNIQUE INDEX IF NOT EXISTS idx_stripe_connections_org_environment
             ON stripe_connections(organisation_id, environment)",
            None,
        )?;
        Ok(())
    }
}

impl StripeConnectionRepositoryTrait for SqlStripeConnectionRepository {
    fn list_for_organisation(
        &self,
        organisation_id: &str,
    ) -> Result<Vec<StripeConnectionReadModel>> {
        let rows: Vec<StripeConnectionRow> = self
            .sql
            .exec(
                "SELECT * FROM stripe_connections
                 WHERE organisation_id = ?1 AND state != 'disconnected'
                 ORDER BY environment ASC",
                vec![organisation_id.into()],
            )
            .context("Failed to query Stripe connections")?
            .to_array()
            .context("Failed to parse Stripe connection rows")?;
        rows.into_iter()
            .map(StripeConnectionRow::into_read_model)
            .collect()
    }

    fn get(&self, stripe_connection_id: &str) -> Result<Option<StripeConnectionReadModel>> {
        let rows: Vec<StripeConnectionRow> = self
            .sql
            .exec(
                "SELECT * FROM stripe_connections WHERE stripe_connection_id = ?1 LIMIT 1",
                vec![stripe_connection_id.into()],
            )
            .context("Failed to query Stripe connection")?
            .to_array()
            .context("Failed to parse Stripe connection row")?;
        rows.into_iter()
            .next()
            .map(StripeConnectionRow::into_read_model)
            .transpose()
    }

    fn upsert(&self, model: &StripeConnectionReadModel) -> Result<()> {
        let row = StripeConnectionRow::from_read_model(model);
        self.sql
            .exec(
                "INSERT INTO stripe_connections (
                    stripe_connection_id, organisation_id, environment, state,
                    provider_config_key, nango_connection_id, stripe_account_id,
                    display_name, last_error_code, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(stripe_connection_id) DO UPDATE SET
                    state = ?4,
                    provider_config_key = ?5,
                    nango_connection_id = ?6,
                    stripe_account_id = ?7,
                    display_name = ?8,
                    last_error_code = ?9,
                    updated_at = ?11",
                Some(vec![
                    row.stripe_connection_id.into(),
                    row.organisation_id.into(),
                    row.environment.into(),
                    row.state.into(),
                    row.provider_config_key.into(),
                    row.nango_connection_id.into(),
                    row.stripe_account_id.into(),
                    row.display_name.into(),
                    row.last_error_code.into(),
                    row.created_at.into(),
                    row.updated_at.into(),
                ]),
            )
            .context("Failed to upsert Stripe connection")?;
        Ok(())
    }
}
