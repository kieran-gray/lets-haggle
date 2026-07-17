use lets_haggle_cloud_core::{HaggleSessionSummary, SessionInitialization};
use lets_haggle_event_sourcing_rs::Aggregate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    commands::SessionRequestDomainCommand,
    events::{
        SessionInitializationConfirmed, SessionRequestEvent, SessionRequested,
        SessionSummaryRecorded,
    },
    exceptions::SessionRequestDomainError,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRequest {
    aggregate_id: Uuid,
    request_id: String,
    initialization: SessionInitialization,
    initialized_session_version: Option<u64>,
    latest_summary: Option<HaggleSessionSummary>,
}

impl SessionRequest {
    pub fn request_id(&self) -> &str {
        &self.request_id
    }

    pub fn initialization(&self) -> &SessionInitialization {
        &self.initialization
    }

    fn from_requested(event: &SessionRequested) -> Self {
        Self {
            aggregate_id: event.aggregate_id,
            request_id: event.request_id.clone(),
            initialization: event.initialization.clone(),
            initialized_session_version: None,
            latest_summary: None,
        }
    }
}

impl Aggregate for SessionRequest {
    const AGGREGATE_TYPE: &'static str = "session_request";

    type Command = SessionRequestDomainCommand;
    type Error = SessionRequestDomainError;
    type Event = SessionRequestEvent;

    fn aggregate_id(&self) -> String {
        self.aggregate_id.to_string()
    }

    fn apply(&mut self, event: &Self::Event) {
        match event {
            SessionRequestEvent::SessionRequested(_) => {}
            SessionRequestEvent::SessionInitializationConfirmed(event) => {
                self.initialized_session_version = Some(event.session_version);
            }
            SessionRequestEvent::SessionSummaryRecorded(event) => {
                self.latest_summary = Some(event.summary.clone());
            }
        }
    }

    fn handle_command(
        state: Option<&Self>,
        command: Self::Command,
    ) -> Result<Vec<Self::Event>, Self::Error> {
        match command {
            SessionRequestDomainCommand::Request {
                aggregate_id,
                request_id,
                initialization,
            } => {
                if let Some(existing) = state {
                    if existing.aggregate_id == aggregate_id
                        && existing.request_id == request_id
                        && same_initialization_request(
                            &existing.initialization,
                            initialization.as_ref(),
                        )
                    {
                        return Ok(Vec::new());
                    }
                    return Err(SessionRequestDomainError::AlreadyExists);
                }
                Ok(vec![SessionRequestEvent::SessionRequested(Box::new(
                    SessionRequested {
                        aggregate_id,
                        request_id,
                        initialization: *initialization,
                    },
                ))])
            }
            SessionRequestDomainCommand::ConfirmInitialized {
                aggregate_id,
                session_id,
                session_version,
                initialized_at,
            } => {
                let request = state.ok_or(SessionRequestDomainError::NotFound)?;
                ensure_identity(request, aggregate_id, &session_id)?;
                if request.initialized_session_version == Some(session_version) {
                    return Ok(Vec::new());
                }
                Ok(vec![SessionRequestEvent::SessionInitializationConfirmed(
                    SessionInitializationConfirmed {
                        aggregate_id,
                        session_id,
                        session_version,
                        initialized_at,
                    },
                )])
            }
            SessionRequestDomainCommand::RecordSummary {
                aggregate_id,
                summary,
            } => {
                let request = state.ok_or(SessionRequestDomainError::NotFound)?;
                ensure_identity(request, aggregate_id, &summary.session_id)?;
                if request
                    .latest_summary
                    .as_ref()
                    .is_some_and(|current| current.session_version >= summary.session_version)
                {
                    return Ok(Vec::new());
                }
                Ok(vec![SessionRequestEvent::SessionSummaryRecorded(
                    SessionSummaryRecorded {
                        aggregate_id,
                        summary,
                    },
                )])
            }
        }
    }

    fn from_events(events: &[Self::Event]) -> Option<Self> {
        let (first, rest) = events.split_first()?;
        let SessionRequestEvent::SessionRequested(requested) = first else {
            return None;
        };
        let mut request = Self::from_requested(requested);
        for event in rest {
            if matches!(event, SessionRequestEvent::SessionRequested(_)) {
                return None;
            }
            request.apply(event);
        }
        Some(request)
    }
}

fn same_initialization_request(
    existing: &SessionInitialization,
    requested: &SessionInitialization,
) -> bool {
    let mut existing = existing.clone();
    let mut requested = requested.clone();
    existing.customer_contact_email_ciphertext.clear();
    existing.customer_resume_secret_ciphertext.clear();
    requested.customer_contact_email_ciphertext.clear();
    requested.customer_resume_secret_ciphertext.clear();
    existing == requested
}

fn ensure_identity(
    request: &SessionRequest,
    aggregate_id: Uuid,
    session_id: &str,
) -> Result<(), SessionRequestDomainError> {
    if request.aggregate_id != aggregate_id || request.initialization.session_id != session_id {
        return Err(SessionRequestDomainError::IdentityMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lets_haggle_cloud_core::{
        BillingInterval, BillingMode, OfferCheckoutConfiguration, OfferCheckoutMode,
        OfferConfiguration, OfferTheme, PublicOfferView,
    };

    use super::*;

    fn initialization() -> SessionInitialization {
        let configuration = OfferConfiguration {
            name: "Plan".into(),
            merchant_display_name: "Acme".into(),
            currency: "gbp".into(),
            billing_mode: BillingMode::Subscription,
            billing_interval: Some(BillingInterval::Month),
            checkout: OfferCheckoutConfiguration {
                mode: OfferCheckoutMode::MerchantManaged,
                stripe_connection_id: None,
                stripe_connected_account_id: None,
                success_url: None,
                cancel_url: None,
            },
            catalog_snapshot: Vec::new(),
            policy: Vec::new(),
            allowed_origins: vec!["https://shop.example.com".into()],
            terms_version: "terms_1".into(),
            terms_url: "https://example.com/terms".into(),
            response_expectation_hours: 24,
            theme: OfferTheme {
                primary: "p".into(),
                surface: "s".into(),
                text: "t".into(),
                muted: "m".into(),
                border: "b".into(),
            },
        };
        SessionInitialization {
            session_id: "hgl_test.AAAAAAAAAAAAAAAAAAAAAA".into(),
            organisation_id: "org_1".into(),
            offer_id: "offer".into(),
            offer_config_version: 1,
            owner_user_id: "user_1".into(),
            customer_participant_id: "customer_1".into(),
            customer_contact_email_ciphertext: "cipher".into(),
            customer_contact_display: "a***@example.com".into(),
            customer_email_hmac: "hmac".into(),
            customer_resume_secret_ciphertext: "resume".into(),
            customer_resume_secret_hash: "hash".into(),
            customer_resume_expires_at: "2026-07-16T12:30:00Z".into(),
            public_offer: PublicOfferView {
                offer_id: "offer".into(),
                config_version: 1,
                name: "Plan".into(),
                merchant_display_name: "Acme".into(),
                currency: "gbp".into(),
                billing_mode: BillingMode::Subscription,
                billing_interval: Some(BillingInterval::Month),
                checkout_mode: OfferCheckoutMode::MerchantManaged,
                items: Vec::new(),
                baseline_total: 0,
                terms_version: "terms_1".into(),
                terms_url: "https://example.com/terms".into(),
                response_expectation_hours: 24,
                theme: configuration.theme.clone(),
            },
            private_offer_configuration: configuration,
            requested_at: "2026-07-16T12:00:00Z".into(),
            expires_at: "2026-07-23T12:00:00Z".into(),
        }
    }

    #[test]
    fn replaying_identical_creation_is_idempotent() {
        let aggregate_id = Uuid::nil();
        let command = SessionRequestDomainCommand::Request {
            aggregate_id,
            request_id: "request_1".into(),
            initialization: Box::new(initialization()),
        };
        let events = SessionRequest::handle_command(None, command.clone()).expect("request");
        let state = SessionRequest::from_events(&events).expect("state");
        assert!(
            SessionRequest::handle_command(Some(&state), command)
                .expect("replay")
                .is_empty()
        );
    }

    #[test]
    fn replaying_equivalent_creation_ignores_random_encryption_nonces() {
        let aggregate_id = Uuid::nil();
        let command = SessionRequestDomainCommand::Request {
            aggregate_id,
            request_id: "request_1".into(),
            initialization: Box::new(initialization()),
        };
        let events = SessionRequest::handle_command(None, command).expect("request");
        let state = SessionRequest::from_events(&events).expect("state");
        let mut retry = initialization();
        retry.customer_contact_email_ciphertext = "cipher-with-another-nonce".into();
        retry.customer_resume_secret_ciphertext = "resume-with-another-nonce".into();
        let replay = SessionRequestDomainCommand::Request {
            aggregate_id,
            request_id: "request_1".into(),
            initialization: Box::new(retry),
        };
        assert!(
            SessionRequest::handle_command(Some(&state), replay)
                .expect("replay")
                .is_empty()
        );
    }

    #[test]
    fn replaying_creation_with_changed_contact_is_rejected() {
        let aggregate_id = Uuid::nil();
        let command = SessionRequestDomainCommand::Request {
            aggregate_id,
            request_id: "request_1".into(),
            initialization: Box::new(initialization()),
        };
        let events = SessionRequest::handle_command(None, command).expect("request");
        let state = SessionRequest::from_events(&events).expect("state");
        let mut changed = initialization();
        changed.customer_email_hmac = "another-contact".into();
        let replay = SessionRequestDomainCommand::Request {
            aggregate_id,
            request_id: "request_1".into(),
            initialization: Box::new(changed),
        };
        assert!(matches!(
            SessionRequest::handle_command(Some(&state), replay),
            Err(SessionRequestDomainError::AlreadyExists)
        ));
    }
}
