use anyhow::{Context, Result, anyhow};
use worker::SqlStorage;

use super::{
    read_model::{OfferReadModel, OfferRow},
    sync_projector::OfferRepositoryTrait,
};

pub struct SqlOfferRepository {
    sql: SqlStorage,
}

impl SqlOfferRepository {
    pub fn create(sql: SqlStorage) -> Self {
        Self { sql }
    }

    pub fn init_schema(&self) -> Result<()> {
        self.sql
            .exec(
                "CREATE TABLE IF NOT EXISTS offers (
                    offer_aggregate_id TEXT PRIMARY KEY,
                    offer_id TEXT NOT NULL UNIQUE,
                    organisation_id TEXT NOT NULL,
                    owner_user_id TEXT NOT NULL,
                    lifecycle TEXT NOT NULL,
                    config_version INTEGER NOT NULL,
                    configuration TEXT NOT NULL,
                    baseline_total INTEGER NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )",
                None,
            )
            .map_err(|error| anyhow!("Failed to create offers table: {error}"))?;
        self.sql.exec(
            "CREATE INDEX IF NOT EXISTS idx_offers_owner_updated ON offers(owner_user_id, updated_at)",
            None,
        )?;
        Ok(())
    }
}

impl OfferRepositoryTrait for SqlOfferRepository {
    fn list_for_owner(&self, owner_user_id: &str) -> Result<Vec<OfferReadModel>> {
        let rows: Vec<OfferRow> = self
            .sql
            .exec(
                "SELECT * FROM offers WHERE owner_user_id = ?1 ORDER BY updated_at DESC",
                vec![owner_user_id.into()],
            )
            .context("Failed to query offers")?
            .to_array()
            .context("Failed to parse offer rows")?;
        rows.into_iter().map(OfferRow::into_read_model).collect()
    }

    fn get(&self, offer_id: &str) -> Result<Option<OfferReadModel>> {
        let rows: Vec<OfferRow> = self
            .sql
            .exec(
                "SELECT * FROM offers WHERE offer_id = ?1 LIMIT 1",
                vec![offer_id.into()],
            )
            .context("Failed to query offer")?
            .to_array()
            .context("Failed to parse offer row")?;
        rows.into_iter()
            .next()
            .map(OfferRow::into_read_model)
            .transpose()
    }

    fn upsert(&self, model: &OfferReadModel) -> Result<()> {
        let row = OfferRow::from_read_model(model)?;
        self.sql
            .exec(
                "INSERT INTO offers (
                    offer_aggregate_id, offer_id, organisation_id, owner_user_id,
                    lifecycle, config_version, configuration, baseline_total,
                    created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(offer_aggregate_id) DO UPDATE SET
                    lifecycle = ?5,
                    config_version = ?6,
                    configuration = ?7,
                    baseline_total = ?8,
                    updated_at = ?10",
                Some(vec![
                    row.offer_aggregate_id.into(),
                    row.offer_id.into(),
                    row.organisation_id.into(),
                    row.owner_user_id.into(),
                    row.lifecycle.into(),
                    row.config_version.into(),
                    row.configuration.into(),
                    row.baseline_total.into(),
                    row.created_at.into(),
                    row.updated_at.into(),
                ]),
            )
            .context("Failed to upsert offer")?;
        Ok(())
    }
}
