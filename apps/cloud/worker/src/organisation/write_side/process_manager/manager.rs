use std::rc::Rc;

use anyhow::{Context, Result};
use lets_haggle_event_sourcing_rs::{EventRowDecode, EventStoreTrait};
use tracing::{error, info};

use crate::organisation::{
    domain_event::DomainEvent,
    write_side::{
        domain::session_request::SessionRequestEvent,
        domain::stripe_catalog::StripeCatalogEvent,
        process_manager::{Effect, EffectExecutor, EffectLedger, IdempotencyKey},
    },
};

pub struct ProcessManager<E: EffectExecutor> {
    ledger: EffectLedger,
    executor: E,
    event_store: Rc<dyn EventStoreTrait>,
    default_batch_size: i64,
    max_retry_attempts: i64,
}

impl<E: EffectExecutor> ProcessManager<E> {
    pub fn new(
        ledger: EffectLedger,
        executor: E,
        event_store: Rc<dyn EventStoreTrait>,
        default_batch_size: i64,
        max_retry_attempts: i64,
    ) -> Self {
        Self {
            ledger,
            executor,
            event_store,
            default_batch_size,
            max_retry_attempts,
        }
    }

    fn effects_for(event: &DomainEvent, sequence: i64) -> Vec<Effect> {
        match event {
            DomainEvent::SessionRequest(SessionRequestEvent::SessionRequested(event)) => {
                vec![Effect::InitializeHaggleSession {
                    initialization: Box::new(event.initialization.clone()),
                    idempotency_key: IdempotencyKey::for_command(
                        &event.initialization.session_id,
                        sequence,
                        "initialize_haggle_session",
                    ),
                }]
            }
            DomainEvent::StripeCatalog(StripeCatalogEvent::StripeCatalogSyncRequested(event)) => {
                vec![Effect::SynchronizeStripeCatalog {
                    job: event.job.clone(),
                    idempotency_key: IdempotencyKey::for_command(
                        &event.job.stripe_catalog_id.to_string(),
                        sequence,
                        "synchronize_stripe_catalog",
                    ),
                }]
            }
            DomainEvent::Offer(_)
            | DomainEvent::SessionRequest(_)
            | DomainEvent::StripeCatalog(_)
            | DomainEvent::StripeConnection(_) => Vec::new(),
        }
    }

    pub fn process_new_events(&self) -> Result<()> {
        let last_sequence = self.ledger.get_last_processed_sequence()?;
        let events = self
            .event_store
            .events_since(last_sequence, self.default_batch_size)
            .context("Could not load process-manager events")?;
        if events.is_empty() {
            return Ok(());
        }
        let mut pending_effects = Vec::new();
        let mut final_sequence = last_sequence;
        for event_row in events {
            let envelope = DomainEvent::envelope_from_row(&event_row)?;
            final_sequence = envelope.metadata.sequence;
            pending_effects.extend(
                Self::effects_for(&envelope.event, final_sequence)
                    .into_iter()
                    .map(|effect| (effect, final_sequence)),
            );
        }
        self.ledger
            .persist_effects(&pending_effects, final_sequence)
            .context("Could not persist process-manager effects")
    }

    pub async fn dispatch_pending_effects(&self) -> Result<()> {
        let pending = self.ledger.get_pending_effects(self.max_retry_attempts)?;
        let mut had_failure = false;
        for record in pending {
            self.ledger.mark_dispatched(&record.effect_id)?;
            let effect: Effect = serde_json::from_str(&record.effect_payload)?;
            match self.executor.execute(&effect).await {
                Ok(()) => self.ledger.mark_completed(&record.effect_id)?,
                Err(error) => {
                    had_failure = true;
                    let exhausted = record.attempts + 1 >= self.max_retry_attempts;
                    self.ledger
                        .mark_failed(&record.effect_id, &error.to_string(), exhausted)?;
                    error!(effect_id = %record.effect_id, %error, "Process-manager effect needs attention");
                }
            }
        }
        if had_failure {
            anyhow::bail!("One or more process-manager effects did not complete");
        }
        Ok(())
    }

    pub async fn on_alarm(&self) -> Result<()> {
        info!("Processing Organisation effects");
        self.process_new_events()?;
        self.dispatch_pending_effects().await
    }
}
