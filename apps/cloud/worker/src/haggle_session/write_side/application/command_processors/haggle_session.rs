use std::rc::Rc;

use chrono::{SecondsFormat, Utc};
use lets_haggle_cloud_core::{
    HaggleSessionCommand, SessionInitialization, haggle_session_aggregate_id,
};
use lets_haggle_event_sourcing_rs::{Aggregate, AggregateRepositoryTrait, apply_events};
use lets_haggle_workers_shared::User;

use crate::haggle_session::{
    authorization::{ensure_org, is_internal, participant, require_internal},
    exceptions::AppError,
    write_side::domain::haggle_session::{
        HaggleSession, HaggleSessionDomainCommand, HaggleSessionError, HaggleSessionEvent,
    },
};

#[derive(Clone)]
pub struct HaggleSessionCommandProcessor {
    repository: Rc<dyn AggregateRepositoryTrait<HaggleSession>>,
}

pub enum SessionCommandOutcome {
    Applied(HaggleSession),
    Expired(HaggleSession),
}

impl HaggleSessionCommandProcessor {
    pub fn new(repository: Rc<dyn AggregateRepositoryTrait<HaggleSession>>) -> Self {
        Self { repository }
    }

    pub fn initialize(
        &self,
        initialization: SessionInitialization,
        user: &User,
    ) -> Result<HaggleSession, AppError> {
        if !is_internal(user) {
            return Err(AppError::Forbidden(
                "Session initialization requires the process manager".to_string(),
            ));
        }
        let aggregate_id = haggle_session_aggregate_id(&initialization.session_id).to_string();
        let state = self.repository.load(&aggregate_id)?;
        let events = HaggleSession::handle_command(
            state.as_ref(),
            HaggleSessionDomainCommand::Initialize(Box::new(initialization)),
        )?;
        self.save(state, &events, user.user_id.clone())
    }

    pub fn handle_command(
        &self,
        command: HaggleSessionCommand,
        user: &User,
    ) -> Result<SessionCommandOutcome, AppError> {
        let session_id = command.routing_key();
        let aggregate_id = haggle_session_aggregate_id(&session_id);
        let state = self
            .repository
            .load(&aggregate_id.to_string())?
            .ok_or_else(|| AppError::NotFound("Haggle session not found".to_string()))?;
        ensure_org(&state, user)?;
        let occurred_at = now();
        let domain = match command {
            HaggleSessionCommand::MakeCounterProposal {
                command_id,
                expected_session_version,
                based_on_proposal_version,
                proposal,
                ..
            } => HaggleSessionDomainCommand::Counter {
                aggregate_id,
                actor: participant(&state, user)?,
                command_id,
                expected_session_version,
                based_on_proposal_version,
                proposal,
                occurred_at: occurred_at.clone(),
            },
            HaggleSessionCommand::AcceptProposal {
                command_id,
                expected_session_version,
                proposal_version,
                terms_hash,
                ..
            } => HaggleSessionDomainCommand::Accept {
                aggregate_id,
                actor: participant(&state, user)?,
                command_id,
                expected_session_version,
                proposal_version,
                terms_hash,
                occurred_at: occurred_at.clone(),
            },
            HaggleSessionCommand::DeclineHaggleSession {
                command_id,
                expected_session_version,
                ..
            } => HaggleSessionDomainCommand::Decline {
                aggregate_id,
                actor: participant(&state, user)?,
                command_id,
                expected_session_version,
                occurred_at: occurred_at.clone(),
            },
            HaggleSessionCommand::ResumeCustomerSession {
                command_id,
                resume_secret_hash,
                next_token_version,
                ..
            } => {
                require_internal(user)?;
                HaggleSessionDomainCommand::ResumeCustomer {
                    aggregate_id,
                    command_id,
                    resume_secret_hash,
                    next_token_version,
                    occurred_at: occurred_at.clone(),
                }
            }
            HaggleSessionCommand::RecordNotificationDelivery {
                command_id,
                message_id,
                notification_kind,
                accepted,
                reason_code,
                ..
            } => {
                require_internal(user)?;
                HaggleSessionDomainCommand::RecordNotification {
                    aggregate_id,
                    command_id,
                    message_id,
                    notification_kind,
                    accepted,
                    reason_code,
                    occurred_at: occurred_at.clone(),
                }
            }
            HaggleSessionCommand::RecordCheckoutPrepared {
                command_id,
                agreement_version,
                attempt,
                connected_account_id,
                stripe_checkout_session_id,
                checkout_url,
                idempotency_key,
                ..
            } => {
                require_internal(user)?;
                HaggleSessionDomainCommand::RecordCheckoutPrepared {
                    aggregate_id,
                    command_id,
                    agreement_version,
                    attempt,
                    connected_account_id,
                    stripe_checkout_session_id,
                    checkout_url,
                    idempotency_key,
                    occurred_at: occurred_at.clone(),
                }
            }
            HaggleSessionCommand::RecordCheckoutAttention {
                command_id,
                agreement_version,
                attempt,
                reason_code,
                ..
            } => {
                require_internal(user)?;
                HaggleSessionDomainCommand::RecordCheckoutAttention {
                    aggregate_id,
                    command_id,
                    agreement_version,
                    attempt,
                    reason_code,
                    occurred_at: occurred_at.clone(),
                }
            }
        };
        let participant_command = matches!(
            &domain,
            HaggleSessionDomainCommand::Counter { .. }
                | HaggleSessionDomainCommand::Accept { .. }
                | HaggleSessionDomainCommand::Decline { .. }
        );
        let events = match HaggleSession::handle_command(Some(&state), domain) {
            Ok(events) => events,
            Err(HaggleSessionError::SessionClosed) if participant_command => {
                let expiry_events = HaggleSession::handle_command(
                    Some(&state),
                    HaggleSessionDomainCommand::Expire {
                        aggregate_id,
                        occurred_at,
                    },
                )?;
                if expiry_events.is_empty() {
                    return Err(HaggleSessionError::SessionClosed.into());
                }
                let expired = self.save(
                    Some(state),
                    &expiry_events,
                    "lets-haggle-internal-expiry".to_string(),
                )?;
                return Ok(SessionCommandOutcome::Expired(expired));
            }
            Err(error) => return Err(error.into()),
        };
        self.save(Some(state), &events, user.user_id.clone())
            .map(SessionCommandOutcome::Applied)
    }

    pub fn expire(&self, session_id: &str) -> Result<Option<HaggleSession>, AppError> {
        let aggregate_id = haggle_session_aggregate_id(session_id);
        let Some(state) = self.repository.load(&aggregate_id.to_string())? else {
            return Ok(None);
        };
        let events = HaggleSession::handle_command(
            Some(&state),
            HaggleSessionDomainCommand::Expire {
                aggregate_id,
                occurred_at: now(),
            },
        )?;
        if events.is_empty() {
            return Ok(None);
        }
        self.save(
            Some(state),
            &events,
            "lets-haggle-internal-expiry".to_string(),
        )
        .map(Some)
    }

    fn save(
        &self,
        state: Option<HaggleSession>,
        events: &[HaggleSessionEvent],
        user_id: String,
    ) -> Result<HaggleSession, AppError> {
        if events.is_empty() {
            return state.ok_or_else(|| AppError::Internal("Session state is missing".to_string()));
        }
        let updated = apply_events(state, events)
            .ok_or_else(|| AppError::Internal("Could not rebuild the haggle".to_string()))?;
        self.repository.save(&updated, events, user_id)?;
        Ok(updated)
    }
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}
