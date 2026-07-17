use std::rc::Rc;

use anyhow::{Context, Result};
use lets_haggle_cloud_core::jobs::{
    CommerceQueueMessage, CustomerSessionResumeJob, NotificationQueueMessage,
    OwnerSessionNotificationJob, StripeCheckoutJob, StripeCheckoutLineItem,
};
use lets_haggle_cloud_core::{
    ApiCommand, CheckoutStatus, HaggleSessionSummary, OfferCheckoutMode, ParticipantRole,
    SessionRequestCommand,
};
use lets_haggle_event_sourcing_rs::{Aggregate, EventStoreTrait};
use tracing::{error, info};

use crate::haggle_session::write_side::domain::haggle_session::{
    HaggleSession, HaggleSessionEvent, HaggleSessionEventKind,
};

use super::{Effect, EffectExecutor, EffectLedger, IdempotencyKey};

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

    fn effects_for(event: &HaggleSessionEvent, sequence: i64) -> Result<Vec<Effect>> {
        let initialization = &event.snapshot.initialization;
        let session_id = initialization.session_id.as_str();
        let organisation_id = initialization.organisation_id.clone();
        let mut effects = Vec::new();

        if matches!(event.kind, HaggleSessionEventKind::Initialized) {
            effects.push(Effect::CallOrganisation {
                organisation_id: organisation_id.clone(),
                command: Box::new(ApiCommand::SessionRequest(
                    SessionRequestCommand::ConfirmHaggleSessionInitialized {
                        organisation_id: organisation_id.clone(),
                        session_id: session_id.to_string(),
                        session_version: event.snapshot.session_version,
                        initialized_at: event.snapshot.last_activity_at.clone(),
                    },
                )),
                idempotency_key: IdempotencyKey::for_effect(
                    session_id,
                    sequence,
                    "confirm_initialization",
                ),
            });
        }

        let current = &event.snapshot.current_proposal;
        let summary = HaggleSessionSummary {
            session_id: session_id.to_string(),
            lifecycle: event.snapshot.lifecycle,
            turn: event.snapshot.turn,
            proposal_version: current.proposal_version,
            total: current.total,
            currency: current.currency.clone(),
            session_version: event.snapshot.session_version,
            last_activity_at: event.snapshot.last_activity_at.clone(),
        };
        effects.push(Effect::CallOrganisation {
            organisation_id: organisation_id.clone(),
            command: Box::new(ApiCommand::SessionRequest(
                SessionRequestCommand::RecordHaggleSessionSummary {
                    organisation_id: organisation_id.clone(),
                    summary,
                },
            )),
            idempotency_key: IdempotencyKey::for_effect(session_id, sequence, "record_summary"),
        });

        match &event.kind {
            HaggleSessionEventKind::Initialized => {
                let customer_key = format!("{session_id}:{sequence}:customer_resume");
                effects.push(Effect::SendNotification {
                    message: NotificationQueueMessage::CustomerSessionResume(
                        CustomerSessionResumeJob {
                            session_id: session_id.to_string(),
                            organisation_id: organisation_id.clone(),
                            customer_contact_email_ciphertext: initialization
                                .customer_contact_email_ciphertext
                                .clone(),
                            customer_resume_secret_ciphertext: initialization
                                .customer_resume_secret_ciphertext
                                .clone(),
                            customer_contact_display: initialization
                                .customer_contact_display
                                .clone(),
                            offer_name: initialization.public_offer.name.clone(),
                            message_id: format!("haggle:{customer_key}"),
                            idempotency_key: customer_key.clone(),
                        },
                    ),
                    idempotency_key: IdempotencyKey(customer_key),
                });
                let owner_key = format!("{session_id}:{sequence}:owner_initial");
                effects.push(Effect::SendNotification {
                    message: NotificationQueueMessage::OwnerSessionNotification(
                        OwnerSessionNotificationJob {
                            session_id: session_id.to_string(),
                            organisation_id: organisation_id.clone(),
                            owner_user_id: initialization.owner_user_id.clone(),
                            customer_contact_display: initialization
                                .customer_contact_display
                                .clone(),
                            offer_name: initialization.public_offer.name.clone(),
                            total: event.snapshot.current_proposal.total,
                            currency: initialization.public_offer.currency.clone(),
                            message_id: format!("haggle:{owner_key}"),
                            idempotency_key: owner_key.clone(),
                        },
                    ),
                    idempotency_key: IdempotencyKey(owner_key),
                });
            }
            HaggleSessionEventKind::CounterProposed { proposal }
                if proposal.proposer == ParticipantRole::Customer =>
            {
                let owner_key = format!("{session_id}:{sequence}:owner_counter");
                effects.push(Effect::SendNotification {
                    message: NotificationQueueMessage::OwnerSessionNotification(
                        OwnerSessionNotificationJob {
                            session_id: session_id.to_string(),
                            organisation_id: organisation_id.clone(),
                            owner_user_id: initialization.owner_user_id.clone(),
                            customer_contact_display: initialization
                                .customer_contact_display
                                .clone(),
                            offer_name: initialization.public_offer.name.clone(),
                            total: proposal.total,
                            currency: proposal.currency.clone(),
                            message_id: format!("haggle:{owner_key}"),
                            idempotency_key: owner_key.clone(),
                        },
                    ),
                    idempotency_key: IdempotencyKey(owner_key),
                });
            }
            _ => {}
        }

        if matches!(event.kind, HaggleSessionEventKind::ProposalAccepted { .. })
            && event.snapshot.checkout.as_ref().is_some_and(|checkout| {
                checkout.mode == OfferCheckoutMode::StripeHosted
                    && checkout.status == CheckoutStatus::Preparing
            })
        {
            let agreement = event
                .snapshot
                .agreement
                .as_ref()
                .context("Checkout agreement is missing")?;
            let checkout = &initialization.private_offer_configuration.checkout;
            let stripe_connection_id = checkout
                .stripe_connection_id
                .context("Checkout Stripe connection is missing")?;
            let connected_account_id = event
                .snapshot
                .checkout_connected_account_id
                .clone()
                .context("Checkout account is missing")?;
            let idempotency_key = event
                .snapshot
                .checkout_idempotency_key
                .clone()
                .context("Checkout idempotency key is missing")?;
            let line_items = agreement
                .proposal
                .items
                .iter()
                .map(|item| {
                    let catalog = initialization
                        .private_offer_configuration
                        .catalog_snapshot
                        .iter()
                        .find(|catalog| catalog.item_id == item.item_id)
                        .context("Checkout catalog item is missing")?;
                    Ok(StripeCheckoutLineItem {
                        item_id: item.item_id.clone(),
                        stripe_product_id: catalog
                            .stripe_product_id
                            .clone()
                            .context("Checkout Product reference is missing")?,
                        quantity: item.quantity,
                        unit_amount: item.unit_amount,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            effects.push(Effect::SendCommerce {
                message: CommerceQueueMessage::PrepareStripeCheckout(StripeCheckoutJob {
                    organisation_id,
                    session_id: session_id.to_string(),
                    agreement_id: agreement.agreement_id.clone(),
                    agreement_version: agreement.agreement_version,
                    terms_hash: agreement.terms_hash.clone(),
                    stripe_connection_id,
                    connected_account_id,
                    billing_mode: agreement.proposal.billing_mode,
                    billing_interval: agreement.proposal.billing_interval,
                    currency: agreement.proposal.currency.clone(),
                    line_items,
                    success_url: checkout
                        .success_url
                        .clone()
                        .context("Checkout success URL is missing")?,
                    cancel_url: checkout
                        .cancel_url
                        .clone()
                        .context("Checkout cancel URL is missing")?,
                    attempt: event.snapshot.checkout_attempt,
                    idempotency_key: idempotency_key.clone(),
                }),
                idempotency_key: IdempotencyKey(idempotency_key),
            });
        }
        Ok(effects)
    }

    pub fn process_new_events(&self) -> Result<()> {
        let last_sequence = self.ledger.get_last_processed_sequence()?;
        let rows = self
            .event_store
            .events_since(last_sequence, self.default_batch_size)
            .context("Could not load session process-manager events")?;
        if rows.is_empty() {
            return Ok(());
        }
        let mut pending_effects = Vec::new();
        let mut final_sequence = last_sequence;
        for row in rows {
            final_sequence = row.sequence;
            if row.aggregate_type != HaggleSession::AGGREGATE_TYPE {
                continue;
            }
            let event: HaggleSessionEvent = serde_json::from_str(&row.event_data)
                .context("Could not decode haggle event for process manager")?;
            pending_effects.extend(
                Self::effects_for(&event, row.sequence)?
                    .into_iter()
                    .map(|effect| (effect, row.sequence)),
            );
        }
        self.ledger
            .persist_effects(&pending_effects, final_sequence)
            .context("Could not persist session process-manager effects")
    }

    pub async fn dispatch_pending_effects(&self) -> Result<()> {
        let pending = self.ledger.get_pending_effects(self.max_retry_attempts)?;
        let mut had_failure = false;
        for record in pending {
            self.ledger.mark_dispatched(&record.effect_id)?;
            let effect: Effect = serde_json::from_str(&record.effect_payload)
                .context("Could not decode persisted session effect")?;
            match self.executor.execute(&effect).await {
                Ok(()) => self.ledger.mark_completed(&record.effect_id)?,
                Err(error) => {
                    had_failure = true;
                    let exhausted = record.attempts + 1 >= self.max_retry_attempts;
                    self.ledger
                        .mark_failed(&record.effect_id, &error.to_string(), exhausted)?;
                    error!(
                        effect_id = %record.effect_id,
                        %error,
                        "Session process-manager effect needs attention"
                    );
                }
            }
        }
        if had_failure {
            anyhow::bail!("One or more session process-manager effects did not complete");
        }
        Ok(())
    }

    pub fn has_pending_work(&self) -> Result<bool> {
        if self.ledger.has_pending_effects(self.max_retry_attempts)? {
            return Ok(true);
        }
        let last_sequence = self.ledger.get_last_processed_sequence()?;
        Ok(!self.event_store.events_since(last_sequence, 1)?.is_empty())
    }

    pub async fn on_alarm(&self) -> Result<()> {
        info!("Processing HaggleSession effects");
        self.process_new_events()?;
        self.dispatch_pending_effects().await
    }
}
