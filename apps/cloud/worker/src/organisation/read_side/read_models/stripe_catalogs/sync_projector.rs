use anyhow::{Result, anyhow};
use lets_haggle_cloud_core::StripeCatalogState;
use lets_haggle_event_sourcing_rs::{EventEnvelope, SyncProjector};

use super::read_model::StripeCatalogReadModel;
use crate::organisation::{
    domain_event::DomainEvent, write_side::domain::stripe_catalog::StripeCatalogEvent,
};

pub trait StripeCatalogRepositoryTrait {
    fn get_by_connection(
        &self,
        stripe_connection_id: &str,
    ) -> Result<Option<StripeCatalogReadModel>>;
    fn get(&self, stripe_catalog_id: &str) -> Result<Option<StripeCatalogReadModel>>;
    fn upsert(&self, model: &StripeCatalogReadModel) -> Result<()>;
}

pub struct StripeCatalogProjector {
    repository: Box<dyn StripeCatalogRepositoryTrait>,
}

impl StripeCatalogProjector {
    pub fn create(repository: Box<dyn StripeCatalogRepositoryTrait>) -> Self {
        Self { repository }
    }
}

impl SyncProjector<DomainEvent> for StripeCatalogProjector {
    fn name(&self) -> &str {
        "StripeCatalogProjector"
    }

    fn project_batch(&self, events: &[EventEnvelope<DomainEvent>]) -> Result<()> {
        for envelope in events {
            let DomainEvent::StripeCatalog(event) = &envelope.event else {
                continue;
            };
            let timestamp = envelope.metadata.timestamp;
            match event {
                StripeCatalogEvent::StripeCatalogSyncRequested(event) => {
                    let job = &event.job;
                    let mut model = self
                        .repository
                        .get(&job.stripe_catalog_id.to_string())?
                        .unwrap_or(StripeCatalogReadModel {
                            stripe_catalog_id: job.stripe_catalog_id,
                            stripe_connection_id: job.stripe_connection_id,
                            organisation_id: job.organisation_id.clone(),
                            environment: job.environment,
                            stripe_account_id: job.stripe_account_id.clone(),
                            state: StripeCatalogState::Syncing,
                            current_sync_id: job.sync_id,
                            products: Vec::new(),
                            prices: Vec::new(),
                            last_synced_at: None,
                            last_error_code: None,
                            updated_at: timestamp,
                        });
                    model.state = StripeCatalogState::Syncing;
                    model.current_sync_id = job.sync_id;
                    model.stripe_account_id.clone_from(&job.stripe_account_id);
                    model.last_error_code = None;
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
                StripeCatalogEvent::StripeCatalogSyncSucceeded(event) => {
                    let mut model = self
                        .repository
                        .get(&event.stripe_catalog_id.to_string())?
                        .ok_or_else(|| anyhow!("Stripe catalog request projection is missing"))?;
                    model.state = StripeCatalogState::Ready;
                    model.products.clone_from(&event.products);
                    model.prices.clone_from(&event.prices);
                    model.last_synced_at = Some(timestamp);
                    model.last_error_code = None;
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
                StripeCatalogEvent::StripeCatalogSyncFailed(event) => {
                    let mut model = self
                        .repository
                        .get(&event.stripe_catalog_id.to_string())?
                        .ok_or_else(|| anyhow!("Stripe catalog request projection is missing"))?;
                    model.state = StripeCatalogState::Attention;
                    model.last_error_code = Some(event.error_code.clone());
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
            }
        }
        Ok(())
    }
}
