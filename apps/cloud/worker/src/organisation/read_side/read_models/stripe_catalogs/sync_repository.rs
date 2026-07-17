use anyhow::{Context, Result, anyhow};
use worker::SqlStorage;

use super::{
    read_model::{StripeCatalogReadModel, StripeCatalogRow},
    sync_projector::StripeCatalogRepositoryTrait,
};

pub struct SqlStripeCatalogRepository {
    sql: SqlStorage,
}

impl SqlStripeCatalogRepository {
    pub fn create(sql: SqlStorage) -> Self {
        Self { sql }
    }

    pub fn init_schema(&self) -> Result<()> {
        self.sql
            .exec(
                "CREATE TABLE IF NOT EXISTS stripe_catalogs (
                    stripe_catalog_id TEXT PRIMARY KEY,
                    stripe_connection_id TEXT NOT NULL UNIQUE,
                    organisation_id TEXT NOT NULL,
                    environment TEXT NOT NULL,
                    stripe_account_id TEXT NOT NULL,
                    state TEXT NOT NULL,
                    current_sync_id TEXT NOT NULL,
                    products_json TEXT NOT NULL,
                    prices_json TEXT NOT NULL,
                    last_synced_at TEXT,
                    last_error_code TEXT,
                    updated_at TEXT NOT NULL
                )",
                None,
            )
            .map_err(|error| anyhow!("Failed to create Stripe catalogs table: {error}"))?;
        Ok(())
    }
}

impl StripeCatalogRepositoryTrait for SqlStripeCatalogRepository {
    fn get_by_connection(
        &self,
        stripe_connection_id: &str,
    ) -> Result<Option<StripeCatalogReadModel>> {
        let rows: Vec<StripeCatalogRow> = self
            .sql
            .exec(
                "SELECT * FROM stripe_catalogs WHERE stripe_connection_id = ?1 LIMIT 1",
                vec![stripe_connection_id.into()],
            )
            .context("Failed to query Stripe catalog")?
            .to_array()
            .context("Failed to parse Stripe catalog row")?;
        rows.into_iter()
            .next()
            .map(StripeCatalogRow::into_read_model)
            .transpose()
    }

    fn get(&self, stripe_catalog_id: &str) -> Result<Option<StripeCatalogReadModel>> {
        let rows: Vec<StripeCatalogRow> = self
            .sql
            .exec(
                "SELECT * FROM stripe_catalogs WHERE stripe_catalog_id = ?1 LIMIT 1",
                vec![stripe_catalog_id.into()],
            )
            .context("Failed to query Stripe catalog")?
            .to_array()
            .context("Failed to parse Stripe catalog row")?;
        rows.into_iter()
            .next()
            .map(StripeCatalogRow::into_read_model)
            .transpose()
    }

    fn upsert(&self, model: &StripeCatalogReadModel) -> Result<()> {
        let row = StripeCatalogRow::from_read_model(model)?;
        self.sql
            .exec(
                "INSERT INTO stripe_catalogs (
                    stripe_catalog_id, stripe_connection_id, organisation_id,
                    environment, stripe_account_id, state, current_sync_id,
                    products_json, prices_json, last_synced_at,
                    last_error_code, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                 ON CONFLICT(stripe_catalog_id) DO UPDATE SET
                    stripe_account_id = ?5,
                    state = ?6,
                    current_sync_id = ?7,
                    products_json = ?8,
                    prices_json = ?9,
                    last_synced_at = ?10,
                    last_error_code = ?11,
                    updated_at = ?12",
                Some(vec![
                    row.stripe_catalog_id.into(),
                    row.stripe_connection_id.into(),
                    row.organisation_id.into(),
                    row.environment.into(),
                    row.stripe_account_id.into(),
                    row.state.into(),
                    row.current_sync_id.into(),
                    row.products_json.into(),
                    row.prices_json.into(),
                    row.last_synced_at.into(),
                    row.last_error_code.into(),
                    row.updated_at.into(),
                ]),
            )
            .context("Failed to upsert Stripe catalog")?;
        Ok(())
    }
}
