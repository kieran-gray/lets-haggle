use anyhow::{Result, anyhow};
use lets_haggle_cloud_core::OfferLifecycle;
use lets_haggle_event_sourcing_rs::{EventEnvelope, SyncProjector};

use super::read_model::OfferReadModel;
use crate::organisation::{domain_event::DomainEvent, write_side::domain::offer::OfferEvent};

pub trait OfferRepositoryTrait {
    fn list_for_owner(&self, owner_user_id: &str) -> Result<Vec<OfferReadModel>>;
    fn get(&self, offer_id: &str) -> Result<Option<OfferReadModel>>;
    fn upsert(&self, model: &OfferReadModel) -> Result<()>;
}

pub struct OfferProjector {
    repository: Box<dyn OfferRepositoryTrait>,
}

impl OfferProjector {
    pub fn create(repository: Box<dyn OfferRepositoryTrait>) -> Self {
        Self { repository }
    }
}

impl SyncProjector<DomainEvent> for OfferProjector {
    fn name(&self) -> &str {
        "OfferProjector"
    }

    fn project_batch(&self, events: &[EventEnvelope<DomainEvent>]) -> Result<()> {
        for envelope in events {
            let DomainEvent::Offer(event) = &envelope.event else {
                continue;
            };
            let timestamp = envelope.metadata.timestamp;
            match event {
                OfferEvent::OfferCreated(event) => {
                    self.repository.upsert(&OfferReadModel {
                        offer_aggregate_id: event.offer_aggregate_id,
                        offer_id: event.offer_id.clone(),
                        organisation_id: event.organisation_id.clone(),
                        owner_user_id: event.owner_user_id.clone(),
                        lifecycle: OfferLifecycle::Draft,
                        config_version: event.config_version,
                        baseline_total: calculate_total(&event.configuration.catalog_snapshot)?,
                        configuration: event.configuration.clone(),
                        created_at: timestamp,
                        updated_at: timestamp,
                    })?;
                }
                OfferEvent::OfferConfigurationUpdated(event) => {
                    let mut model = self
                        .repository
                        .get(&event.offer_id)?
                        .ok_or_else(|| anyhow!("Offer projection is missing its create event"))?;
                    model.config_version = event.config_version;
                    model.baseline_total = calculate_total(&event.configuration.catalog_snapshot)?;
                    model.configuration.clone_from(&event.configuration);
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
                OfferEvent::OfferActivated(event) => {
                    let mut model = self
                        .repository
                        .get(&event.offer_id)?
                        .ok_or_else(|| anyhow!("Offer projection is missing its create event"))?;
                    model.lifecycle = OfferLifecycle::Active;
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
                OfferEvent::OfferPaused(event) => {
                    let mut model = self
                        .repository
                        .get(&event.offer_id)?
                        .ok_or_else(|| anyhow!("Offer projection is missing its create event"))?;
                    model.lifecycle = OfferLifecycle::Paused;
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
            }
        }
        Ok(())
    }
}

fn calculate_total(items: &[lets_haggle_cloud_core::OfferCatalogItemSnapshot]) -> Result<i64> {
    items.iter().try_fold(0_i64, |total, item| {
        let line = item
            .unit_amount
            .checked_mul(i64::from(item.quantity))
            .ok_or_else(|| anyhow!("Offer total is too large"))?;
        total
            .checked_add(line)
            .ok_or_else(|| anyhow!("Offer total is too large"))
    })
}
