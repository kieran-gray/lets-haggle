use anyhow::{Result, anyhow};
use lets_haggle_cloud_core::StripeConnectionState;
use lets_haggle_event_sourcing_rs::{EventEnvelope, SyncProjector};

use super::read_model::StripeConnectionReadModel;
use crate::organisation::{
    domain_event::DomainEvent, write_side::domain::stripe_connection::StripeConnectionEvent,
};

pub trait StripeConnectionRepositoryTrait {
    fn list_for_organisation(
        &self,
        organisation_id: &str,
    ) -> Result<Vec<StripeConnectionReadModel>>;
    fn get(&self, stripe_connection_id: &str) -> Result<Option<StripeConnectionReadModel>>;
    fn upsert(&self, model: &StripeConnectionReadModel) -> Result<()>;
}

pub struct StripeConnectionProjector {
    repository: Box<dyn StripeConnectionRepositoryTrait>,
}

impl StripeConnectionProjector {
    pub fn create(repository: Box<dyn StripeConnectionRepositoryTrait>) -> Self {
        Self { repository }
    }
}

impl SyncProjector<DomainEvent> for StripeConnectionProjector {
    fn name(&self) -> &str {
        "StripeConnectionProjector"
    }

    fn project_batch(&self, events: &[EventEnvelope<DomainEvent>]) -> Result<()> {
        for envelope in events {
            let DomainEvent::StripeConnection(event) = &envelope.event else {
                continue;
            };
            let timestamp = envelope.metadata.timestamp;
            match event {
                StripeConnectionEvent::StripeConnectionInitiated(event) => {
                    let mut model = self
                        .repository
                        .get(&event.stripe_connection_id.to_string())?
                        .unwrap_or(StripeConnectionReadModel {
                            stripe_connection_id: event.stripe_connection_id,
                            organisation_id: event.organisation_id.clone(),
                            environment: event.environment,
                            state: StripeConnectionState::Pending,
                            provider_config_key: None,
                            nango_connection_id: None,
                            stripe_account_id: None,
                            display_name: None,
                            last_error_code: None,
                            created_at: timestamp,
                            updated_at: timestamp,
                        });
                    let preserve_external_identity = model.state
                        == StripeConnectionState::AuthError
                        && model.stripe_account_id.is_some();
                    model.state = StripeConnectionState::Pending;
                    if !preserve_external_identity {
                        model.nango_connection_id = None;
                        model.stripe_account_id = None;
                        model.display_name = None;
                    }
                    model.last_error_code = None;
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
                StripeConnectionEvent::StripeConnectionActivated(event) => {
                    let mut model = self
                        .repository
                        .get(&event.stripe_connection_id.to_string())?
                        .ok_or_else(|| {
                            anyhow!("Stripe connection projection is missing its initiate event")
                        })?;
                    model.state = StripeConnectionState::Active;
                    model.provider_config_key = Some(event.provider_config_key.clone());
                    model.nango_connection_id = Some(event.nango_connection_id.clone());
                    model.stripe_account_id = Some(event.stripe_account_id.clone());
                    model.display_name = Some(event.display_name.clone());
                    model.last_error_code = None;
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
                StripeConnectionEvent::StripeConnectionAuthFailed(event) => {
                    let mut model = self
                        .repository
                        .get(&event.stripe_connection_id.to_string())?
                        .ok_or_else(|| {
                            anyhow!("Stripe connection projection is missing its initiate event")
                        })?;
                    model.state = StripeConnectionState::AuthError;
                    model.last_error_code = Some(event.error_code.clone());
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
                StripeConnectionEvent::StripeConnectionDisconnected(event) => {
                    let mut model = self
                        .repository
                        .get(&event.stripe_connection_id.to_string())?
                        .ok_or_else(|| {
                            anyhow!("Stripe connection projection is missing its initiate event")
                        })?;
                    model.state = StripeConnectionState::Disconnected;
                    model.updated_at = timestamp;
                    self.repository.upsert(&model)?;
                }
            }
        }
        Ok(())
    }
}
