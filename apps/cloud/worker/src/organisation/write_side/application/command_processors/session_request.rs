use std::rc::Rc;

use chrono::{Duration, SecondsFormat, Utc};
use lets_haggle_cloud_core::{
    OfferLifecycle, SessionInitialization, SessionRequestCommand, SessionRequestResult,
    offer_aggregate_id, session_request_aggregate_id,
};
use lets_haggle_event_sourcing_rs::{Aggregate, AggregateRepositoryTrait, apply_events};
use lets_haggle_workers_shared::User;

use crate::organisation::{
    authorization::{Principal, resolve_principal},
    exceptions::AppError,
    offer_id::parse_offer_id,
    session_id::validate_session_id,
    write_side::domain::{
        offer::Offer,
        session_request::{SessionRequest, SessionRequestDomainCommand},
    },
};

#[derive(Clone)]
pub struct SessionRequestCommandProcessor {
    repository: Rc<dyn AggregateRepositoryTrait<SessionRequest>>,
    offer_repository: Rc<dyn AggregateRepositoryTrait<Offer>>,
}

impl SessionRequestCommandProcessor {
    pub fn new(
        repository: Rc<dyn AggregateRepositoryTrait<SessionRequest>>,
        offer_repository: Rc<dyn AggregateRepositoryTrait<Offer>>,
    ) -> Self {
        Self {
            repository,
            offer_repository,
        }
    }

    pub fn handle_command(
        &self,
        command: SessionRequestCommand,
        user: User,
    ) -> Result<SessionRequestResult, AppError> {
        if resolve_principal(&user) != Principal::Internal {
            return Err(AppError::Forbidden(
                "Session requests require an internal gateway".to_string(),
            ));
        }

        let (session_id, customer_participant_id, domain_command) = match command {
            SessionRequestCommand::RequestHaggleSession {
                organisation_id,
                request_id,
                offer_id,
                expected_config_version,
                origin,
                session_id,
                customer_participant_id,
                customer_contact_email_ciphertext,
                customer_contact_display,
                customer_email_hmac,
                customer_resume_secret_ciphertext,
                customer_resume_secret_hash,
            } => {
                validate_session_id(&session_id)?;
                let aggregate_id = session_request_aggregate_id(&session_id);
                if let Some(existing) = self.repository.load(&aggregate_id.to_string())? {
                    if !existing
                        .initialization()
                        .private_offer_configuration
                        .allowed_origins
                        .iter()
                        .any(|allowed| allowed == &origin)
                    {
                        return Err(AppError::Forbidden(
                            "This origin is not allowed for the offer".to_string(),
                        ));
                    }
                    let mut retry = existing.initialization().clone();
                    retry.session_id.clone_from(&session_id);
                    retry.organisation_id.clone_from(&organisation_id);
                    retry.offer_id.clone_from(&offer_id);
                    retry.offer_config_version = expected_config_version;
                    retry
                        .customer_participant_id
                        .clone_from(&customer_participant_id);
                    retry
                        .customer_contact_email_ciphertext
                        .clone_from(&customer_contact_email_ciphertext);
                    retry
                        .customer_contact_display
                        .clone_from(&customer_contact_display);
                    retry.customer_email_hmac.clone_from(&customer_email_hmac);
                    retry
                        .customer_resume_secret_ciphertext
                        .clone_from(&customer_resume_secret_ciphertext);
                    retry
                        .customer_resume_secret_hash
                        .clone_from(&customer_resume_secret_hash);
                    let retry_command = SessionRequestDomainCommand::Request {
                        aggregate_id,
                        request_id,
                        initialization: Box::new(retry),
                    };
                    let retry_events =
                        SessionRequest::handle_command(Some(&existing), retry_command)?;
                    if !retry_events.is_empty() {
                        return Err(AppError::Internal(
                            "Session request retry emitted an unexpected event".to_string(),
                        ));
                    }
                    return Ok(SessionRequestResult {
                        session_id,
                        customer_participant_id: existing
                            .initialization()
                            .customer_participant_id
                            .clone(),
                    });
                }

                let parsed = parse_offer_id(&offer_id)?;
                if parsed.organisation_id != organisation_id {
                    return Err(AppError::NotFound("Offer not found".to_string()));
                }
                let offer = self
                    .offer_repository
                    .load(&offer_aggregate_id(&offer_id).to_string())?
                    .ok_or_else(|| AppError::NotFound("Offer not found".to_string()))?;
                if offer.organisation_id() != organisation_id || offer.offer_id() != offer_id {
                    return Err(AppError::NotFound("Offer not found".to_string()));
                }
                if offer.lifecycle() != OfferLifecycle::Active {
                    return Err(AppError::Gone(
                        "This offer is not currently available".to_string(),
                    ));
                }
                if offer.config_version() != expected_config_version {
                    return Err(AppError::BadRequest(
                        "The offer changed. Reload it before starting a haggle".to_string(),
                    ));
                }
                if !offer
                    .configuration()
                    .allowed_origins
                    .iter()
                    .any(|allowed| allowed == &origin)
                {
                    return Err(AppError::Forbidden(
                        "This origin is not allowed for the offer".to_string(),
                    ));
                }

                let public_offer = offer.public_view()?.ok_or_else(|| {
                    AppError::Gone("This offer is not currently available".to_string())
                })?;
                let requested_at = Utc::now();
                let initialization = SessionInitialization {
                    session_id: session_id.clone(),
                    organisation_id,
                    offer_id,
                    offer_config_version: expected_config_version,
                    owner_user_id: offer.owner_user_id().to_string(),
                    customer_participant_id: customer_participant_id.clone(),
                    customer_contact_email_ciphertext,
                    customer_contact_display,
                    customer_email_hmac,
                    customer_resume_secret_ciphertext,
                    customer_resume_secret_hash,
                    customer_resume_expires_at: (requested_at + Duration::minutes(30))
                        .to_rfc3339_opts(SecondsFormat::Secs, true),
                    public_offer,
                    private_offer_configuration: offer.configuration().clone(),
                    requested_at: requested_at.to_rfc3339_opts(SecondsFormat::Secs, true),
                    expires_at: (requested_at + Duration::days(7))
                        .to_rfc3339_opts(SecondsFormat::Secs, true),
                };
                (
                    session_id,
                    customer_participant_id,
                    SessionRequestDomainCommand::Request {
                        aggregate_id,
                        request_id,
                        initialization: Box::new(initialization),
                    },
                )
            }
            SessionRequestCommand::ConfirmHaggleSessionInitialized {
                organisation_id: _,
                session_id,
                session_version,
                initialized_at,
            } => {
                let aggregate_id = session_request_aggregate_id(&session_id);
                let state = self
                    .repository
                    .load(&aggregate_id.to_string())?
                    .ok_or_else(|| AppError::NotFound("Session request not found".to_string()))?;
                let participant_id = state.initialization().customer_participant_id.clone();
                (
                    session_id.clone(),
                    participant_id,
                    SessionRequestDomainCommand::ConfirmInitialized {
                        aggregate_id,
                        session_id,
                        session_version,
                        initialized_at,
                    },
                )
            }
            SessionRequestCommand::RecordHaggleSessionSummary {
                organisation_id: _,
                summary,
            } => {
                let session_id = summary.session_id.clone();
                let aggregate_id = session_request_aggregate_id(&session_id);
                let state = self
                    .repository
                    .load(&aggregate_id.to_string())?
                    .ok_or_else(|| AppError::NotFound("Session request not found".to_string()))?;
                (
                    session_id,
                    state.initialization().customer_participant_id.clone(),
                    SessionRequestDomainCommand::RecordSummary {
                        aggregate_id,
                        summary,
                    },
                )
            }
        };

        let aggregate_id = domain_command.aggregate_id().to_string();
        let state = self.repository.load(&aggregate_id)?;
        let events = SessionRequest::handle_command(state.as_ref(), domain_command)?;
        if !events.is_empty() {
            let updated = apply_events(state, &events).ok_or_else(|| {
                AppError::Internal("Could not rebuild the session request".to_string())
            })?;
            self.repository.save(&updated, &events, user.user_id)?;
        }

        Ok(SessionRequestResult {
            session_id,
            customer_participant_id,
        })
    }
}
