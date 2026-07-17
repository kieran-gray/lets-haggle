mod domain;

use std::{error::Error, fmt, rc::Rc};

use anyhow::{Context, Result as AnyResult};
use chrono::{DateTime, SecondsFormat, Utc};
use lets_haggle_cloud_core::jobs::{
    CommerceQueueMessage, CustomerSessionResumeJob, NotificationQueueMessage,
    OwnerSessionNotificationJob, StripeCheckoutJob, StripeCheckoutLineItem,
};
use lets_haggle_cloud_core::{
    ApiCommand, ApiQuery, CheckoutStatus, CustomerHaggleView, HaggleLifecycle,
    HaggleSessionCommand, HaggleSessionQuery, HaggleSessionSummary, OfferCheckoutMode,
    OwnerHaggleView, ParticipantRole, ResumeCustomerSessionResult, SessionInitialization,
    SessionRequestCommand, haggle_session_aggregate_id,
};
use lets_haggle_event_sourcing_rs::{
    Aggregate, AggregateRepositoryTrait, CacheTrait, CachedAggregateRepository, EventStoreTrait,
    apply_events,
};
use lets_haggle_workers_shared::User;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};
use worker::{
    DurableObject, Env, Headers, Method, ObjectNamespace, Queue, Request, RequestInit, Response,
    Result, SqlStorage, State, WebSocket, WebSocketIncomingMessage, WebSocketPair, durable_object,
};

use crate::{
    durable_object_purge::{is_purge_request, purge_storage},
    organisation::{
        http::middleware::extract_auth_context,
        write_side::infrastructure::{SqlCache, SqlEventStore},
    },
    schema::ensure_schema,
};
use domain::{HaggleSession, HaggleSessionDomainCommand, HaggleSessionError};

const SCHEMA_VERSION: i64 = 1;

#[derive(Debug)]
enum AppError {
    BadRequest(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    Gone(String),
    Internal(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadRequest(message)
            | Self::Forbidden(message)
            | Self::NotFound(message)
            | Self::Conflict(message)
            | Self::Gone(message)
            | Self::Internal(message) => write!(formatter, "{message}"),
        }
    }
}

impl Error for AppError {}

impl From<HaggleSessionError> for AppError {
    fn from(error: HaggleSessionError) -> Self {
        match error {
            HaggleSessionError::NotFound | HaggleSessionError::IdentityMismatch => {
                Self::NotFound(error.to_string())
            }
            HaggleSessionError::Forbidden => Self::Forbidden(error.to_string()),
            HaggleSessionError::VersionConflict | HaggleSessionError::ProposalConflict => {
                Self::Conflict(error.to_string())
            }
            HaggleSessionError::SessionClosed | HaggleSessionError::InvalidResumeSecret => {
                Self::Gone(error.to_string())
            }
            HaggleSessionError::AlreadyExists | HaggleSessionError::InvalidProposal(_) => {
                Self::BadRequest(error.to_string())
            }
        }
    }
}

impl From<anyhow::Error> for AppError {
    fn from(error: anyhow::Error) -> Self {
        Self::Internal(format!("{error:#}"))
    }
}

impl From<AppError> for Response {
    #[allow(clippy::unwrap_used)]
    fn from(error: AppError) -> Self {
        let (status, message) = match &error {
            AppError::BadRequest(message) => (400, message.as_str()),
            AppError::Forbidden(message) => (403, message.as_str()),
            AppError::NotFound(message) => (404, message.as_str()),
            AppError::Conflict(message) => (409, message.as_str()),
            AppError::Gone(message) => (410, message.as_str()),
            AppError::Internal(_) => (500, "The haggle could not be updated"),
        };
        Response::error(message, status).unwrap()
    }
}

#[derive(Clone)]
struct SessionProcessor {
    repository: Rc<dyn AggregateRepositoryTrait<HaggleSession>>,
}

impl SessionProcessor {
    fn initialize(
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

    fn command(
        &self,
        command: HaggleSessionCommand,
        user: &User,
    ) -> Result<HaggleSession, AppError> {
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
                occurred_at,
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
                occurred_at,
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
                occurred_at,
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
                    occurred_at,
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
                    occurred_at,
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
                    occurred_at,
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
                    occurred_at,
                }
            }
        };
        let events = HaggleSession::handle_command(Some(&state), domain)?;
        self.save(Some(state), &events, user.user_id.clone())
    }

    fn expire(&self, session_id: &str) -> Result<Option<HaggleSession>, AppError> {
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
        self.save(
            Some(state),
            &events,
            "lets-haggle-internal-expiry".to_string(),
        )
        .map(Some)
    }

    fn load(&self, session_id: &str) -> Result<HaggleSession, AppError> {
        self.repository
            .load(&haggle_session_aggregate_id(session_id).to_string())?
            .ok_or_else(|| AppError::NotFound("Haggle session not found".to_string()))
    }

    fn save(
        &self,
        state: Option<HaggleSession>,
        events: &[domain::HaggleSessionEvent],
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

struct HaggleSessionServices {
    processor: SessionProcessor,
    effects: SessionEffects,
}

impl HaggleSessionServices {
    fn from_state(state: &State, env: &Env) -> AnyResult<Self> {
        let sql = state.storage().sql();
        ensure_schema(&sql, SCHEMA_VERSION, || {
            SqlEventStore::create(sql.clone()).init_schema()?;
            SqlCache::new(sql.clone())
                .init_schema()
                .map_err(|error| anyhow::anyhow!(error.to_string()))?;
            Ok(())
        })
        .context("Haggle session schema initialization could not complete")?;
        let event_store: Rc<dyn EventStoreTrait> = Rc::new(SqlEventStore::create(sql.clone()));
        let cache: Rc<dyn CacheTrait> = Rc::new(SqlCache::new(sql));
        let repository: Rc<dyn AggregateRepositoryTrait<HaggleSession>> =
            Rc::new(CachedAggregateRepository::new(event_store.clone(), cache));
        let organisation_namespace = env
            .durable_object("ORGANISATION")
            .context("Missing binding ORGANISATION")?;
        let notification_queue = env
            .queue("HAGGLE_NOTIFICATION_QUEUE")
            .context("Missing HAGGLE_NOTIFICATION_QUEUE binding")?;
        let commerce_queue = env
            .queue("HAGGLE_COMMERCE_QUEUE")
            .context("Missing HAGGLE_COMMERCE_QUEUE binding")?;
        Ok(Self {
            processor: SessionProcessor { repository },
            effects: SessionEffects {
                sql: state.storage().sql(),
                event_store,
                organisation_namespace,
                notification_queue,
                commerce_queue,
            },
        })
    }
}

struct SessionEffects {
    sql: SqlStorage,
    event_store: Rc<dyn EventStoreTrait>,
    organisation_namespace: ObjectNamespace,
    notification_queue: Queue,
    commerce_queue: Queue,
}

impl SessionEffects {
    fn last_sequence(&self) -> AnyResult<i64> {
        #[derive(Deserialize)]
        struct Row {
            last_sequence: i64,
        }
        self.sql.exec(
            "CREATE TABLE IF NOT EXISTS session_effect_checkpoint (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                last_sequence INTEGER NOT NULL
            )",
            None,
        )?;
        Ok(self
            .sql
            .exec(
                "SELECT last_sequence FROM session_effect_checkpoint WHERE id = 1",
                None,
            )?
            .to_array::<Row>()?
            .first()
            .map(|row| row.last_sequence)
            .unwrap_or(0))
    }

    fn save_sequence(&self, sequence: i64) -> AnyResult<()> {
        self.sql.exec(
            "INSERT INTO session_effect_checkpoint (id, last_sequence) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET last_sequence = ?1",
            Some(vec![sequence.into()]),
        )?;
        Ok(())
    }

    async fn dispatch(&self) -> AnyResult<()> {
        let last_sequence = self.last_sequence()?;
        let rows = self.event_store.events_since(last_sequence, 100)?;
        for row in rows {
            if row.aggregate_type != HaggleSession::AGGREGATE_TYPE {
                continue;
            }
            let event: domain::HaggleSessionEvent = serde_json::from_str(&row.event_data)
                .context("Could not decode haggle event for effects")?;
            self.publish_initialization_confirmation(&event).await?;
            self.publish_summary(&event).await?;
            self.publish_notifications(&event, row.sequence).await?;
            self.publish_checkout(&event).await?;
            self.save_sequence(row.sequence)?;
        }
        Ok(())
    }

    async fn publish_initialization_confirmation(
        &self,
        event: &domain::HaggleSessionEvent,
    ) -> AnyResult<()> {
        if !matches!(event.kind, domain::HaggleSessionEventKind::Initialized) {
            return Ok(());
        }
        let initialization = &event.snapshot.initialization;
        let command =
            ApiCommand::SessionRequest(SessionRequestCommand::ConfirmHaggleSessionInitialized {
                organisation_id: initialization.organisation_id.clone(),
                session_id: initialization.session_id.clone(),
                session_version: event.snapshot.session_version,
                initialized_at: event.snapshot.last_activity_at.clone(),
            });
        self.call_organisation(&initialization.organisation_id, &command)
            .await
    }

    async fn publish_summary(&self, event: &domain::HaggleSessionEvent) -> AnyResult<()> {
        let current = &event.snapshot.current_proposal;
        let summary = HaggleSessionSummary {
            session_id: event.snapshot.initialization.session_id.clone(),
            lifecycle: event.snapshot.lifecycle,
            turn: event.snapshot.turn,
            proposal_version: current.proposal_version,
            total: current.total,
            currency: current.currency.clone(),
            session_version: event.snapshot.session_version,
            last_activity_at: event.snapshot.last_activity_at.clone(),
        };
        let command =
            ApiCommand::SessionRequest(SessionRequestCommand::RecordHaggleSessionSummary {
                organisation_id: event.snapshot.initialization.organisation_id.clone(),
                summary,
            });
        self.call_organisation(&event.snapshot.initialization.organisation_id, &command)
            .await
    }

    async fn publish_notifications(
        &self,
        event: &domain::HaggleSessionEvent,
        sequence: i64,
    ) -> AnyResult<()> {
        let initialization = &event.snapshot.initialization;
        let base_key = format!("{}:{sequence}", initialization.session_id);
        let mut messages = Vec::new();
        match &event.kind {
            domain::HaggleSessionEventKind::Initialized => {
                let customer_key = format!("{base_key}:customer_resume");
                messages.push(NotificationQueueMessage::CustomerSessionResume(
                    CustomerSessionResumeJob {
                        session_id: initialization.session_id.clone(),
                        organisation_id: initialization.organisation_id.clone(),
                        customer_contact_email_ciphertext: initialization
                            .customer_contact_email_ciphertext
                            .clone(),
                        customer_resume_secret_ciphertext: initialization
                            .customer_resume_secret_ciphertext
                            .clone(),
                        customer_contact_display: initialization.customer_contact_display.clone(),
                        offer_name: initialization.public_offer.name.clone(),
                        message_id: format!("haggle:{customer_key}"),
                        idempotency_key: customer_key,
                    },
                ));
                let owner_key = format!("{base_key}:owner_initial");
                messages.push(NotificationQueueMessage::OwnerSessionNotification(
                    OwnerSessionNotificationJob {
                        session_id: initialization.session_id.clone(),
                        organisation_id: initialization.organisation_id.clone(),
                        owner_user_id: initialization.owner_user_id.clone(),
                        customer_contact_display: initialization.customer_contact_display.clone(),
                        offer_name: initialization.public_offer.name.clone(),
                        total: event.snapshot.current_proposal.total,
                        currency: initialization.public_offer.currency.clone(),
                        message_id: format!("haggle:{owner_key}"),
                        idempotency_key: owner_key,
                    },
                ));
            }
            domain::HaggleSessionEventKind::CounterProposed { proposal }
                if proposal.proposer == ParticipantRole::Customer =>
            {
                let owner_key = format!("{base_key}:owner_counter");
                messages.push(NotificationQueueMessage::OwnerSessionNotification(
                    OwnerSessionNotificationJob {
                        session_id: initialization.session_id.clone(),
                        organisation_id: initialization.organisation_id.clone(),
                        owner_user_id: initialization.owner_user_id.clone(),
                        customer_contact_display: initialization.customer_contact_display.clone(),
                        offer_name: initialization.public_offer.name.clone(),
                        total: proposal.total,
                        currency: proposal.currency.clone(),
                        message_id: format!("haggle:{owner_key}"),
                        idempotency_key: owner_key,
                    },
                ));
            }
            _ => (),
        }
        for message in messages {
            self.notification_queue
                .send(&message)
                .await
                .map_err(|error| {
                    anyhow::anyhow!("Haggle notification queue send could not complete: {error}")
                })?;
        }
        Ok(())
    }

    async fn publish_checkout(&self, event: &domain::HaggleSessionEvent) -> AnyResult<()> {
        if !matches!(
            event.kind,
            domain::HaggleSessionEventKind::ProposalAccepted { .. }
        ) || event.snapshot.checkout.as_ref().is_none_or(|checkout| {
            checkout.mode != OfferCheckoutMode::StripeHosted
                || checkout.status != CheckoutStatus::Preparing
        }) {
            return Ok(());
        }
        let initialization = &event.snapshot.initialization;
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
            .collect::<AnyResult<Vec<_>>>()?;
        let message = CommerceQueueMessage::PrepareStripeCheckout(StripeCheckoutJob {
            organisation_id: initialization.organisation_id.clone(),
            session_id: initialization.session_id.clone(),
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
            idempotency_key,
        });
        self.commerce_queue
            .send(&message)
            .await
            .map_err(|error| anyhow::anyhow!("Haggle commerce queue send failed: {error}"))
    }

    async fn call_organisation(
        &self,
        organisation_id: &str,
        command: &ApiCommand,
    ) -> AnyResult<()> {
        let headers = Headers::new();
        headers.set(
            "X-User-Info",
            &serde_json::to_string(&User::internal("haggle-session-effects"))?,
        )?;
        headers.set("Content-Type", "application/json")?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(serde_json::to_string(command)?.into()));
        let request =
            Request::new_with_init("https://durable.lets-haggle.invalid/api/command", &init)?;
        let stub = self.organisation_namespace.get_by_name(organisation_id)?;
        let mut response = stub.fetch_with_request(request).await?;
        let status = response.status_code();
        if !(200..300).contains(&status) {
            let detail = response.text().await.unwrap_or_default();
            anyhow::bail!("Organisation summary command returned {status}: {detail}");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SessionAttachment {
    user: User,
    session_id: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum SessionRealtimeMessage<T> {
    Snapshot { data: T },
    Pong,
}

#[durable_object]
pub struct HaggleSessionDurableObject {
    state: State,
    services: HaggleSessionServices,
}

impl DurableObject for HaggleSessionDurableObject {
    #[allow(clippy::panic)]
    fn new(state: State, env: Env) -> Self {
        let services = HaggleSessionServices::from_state(&state, &env)
            .unwrap_or_else(|error| panic!("{error:#}"));
        Self { state, services }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        if is_purge_request(&req) {
            return purge_storage(&self.state).await;
        }
        if req.path() == "/websocket" {
            return self.upgrade(req).await;
        }
        let Ok(user) = extract_auth_context(&req) else {
            return Response::error("Authentication context is required", 401);
        };
        match (req.method(), req.path().as_str()) {
            (Method::Post, "/api/initialize") => {
                let initialization: SessionInitialization = match req.json().await {
                    Ok(value) => value,
                    Err(_) => return Response::error("Session initialization is not valid", 400),
                };
                let session_id = initialization.session_id.clone();
                let result = self.services.processor.initialize(initialization, &user);
                match result {
                    Ok(session) => {
                        self.state.storage().put("session_id", session_id).await?;
                        self.state.storage().set_alarm(0).await?;
                        self.publish_snapshots(&session);
                        Response::from_json(&session.owner_view())
                    }
                    Err(error) => Ok(error.into()),
                }
            }
            (Method::Post, "/api/command") => {
                let command: ApiCommand = match req.json().await {
                    Ok(value) => value,
                    Err(_) => return Response::error("Haggle command is not valid", 400),
                };
                let ApiCommand::HaggleSession(command) = command else {
                    return Response::error("Command does not belong to this haggle", 400);
                };
                let resume = matches!(&command, HaggleSessionCommand::ResumeCustomerSession { .. });
                match self.services.processor.command(command, &user) {
                    Ok(session) => {
                        self.state.storage().set_alarm(0).await?;
                        self.publish_snapshots(&session);
                        if resume && is_internal(&user) {
                            return Response::from_json(&ResumeCustomerSessionResult {
                                session_id: session.initialization().session_id.clone(),
                                organisation_id: session.initialization().organisation_id.clone(),
                                customer_participant_id: session
                                    .initialization()
                                    .customer_participant_id
                                    .clone(),
                                token_version: session.customer_token_version(),
                            });
                        }
                        if is_internal(&user) {
                            return Response::empty();
                        }
                        match response_for(&session, &user) {
                            Ok(response) => Ok(response),
                            Err(error) => Ok(error.into()),
                        }
                    }
                    Err(error) => Ok(error.into()),
                }
            }
            (Method::Post, "/api/query") => {
                let query: ApiQuery = match req.json().await {
                    Ok(value) => value,
                    Err(_) => return Response::error("Haggle query is not valid", 400),
                };
                let ApiQuery::HaggleSession(query) = query else {
                    return Response::error("Query does not belong to this haggle", 400);
                };
                self.query(query, &user)
            }
            _ => Response::error("Not Found", 404),
        }
    }

    async fn websocket_message(
        &self,
        ws: WebSocket,
        message: WebSocketIncomingMessage,
    ) -> Result<()> {
        let is_ping = match message {
            WebSocketIncomingMessage::String(value) => value.contains("ping") || value == "ping",
            WebSocketIncomingMessage::Binary(_) => false,
        };
        if is_ping {
            ws.send_with_str(serde_json::to_string(&SessionRealtimeMessage::<()>::Pong)?)?;
            return Ok(());
        }
        let attachment = ws
            .deserialize_attachment::<SessionAttachment>()?
            .ok_or_else(|| worker::Error::RustError("Session attachment is missing".to_string()))?;
        let session = self
            .services
            .processor
            .load(&attachment.session_id)
            .map_err(|error| worker::Error::RustError(error.to_string()))?;
        send_snapshot(&ws, &session, &attachment.user)
    }

    async fn websocket_close(
        &self,
        _ws: WebSocket,
        _code: usize,
        _reason: String,
        _was_clean: bool,
    ) -> Result<()> {
        Ok(())
    }

    async fn alarm(&self) -> Result<Response> {
        let Some(session_id) = self.state.storage().get::<String>("session_id").await? else {
            return Response::empty();
        };
        if let Err(error) = self.services.effects.dispatch().await {
            return Err(worker::Error::RustError(format!(
                "Haggle effects could not complete: {error:#}"
            )));
        }
        match self.services.processor.expire(&session_id) {
            Ok(Some(session)) => self.publish_snapshots(&session),
            Ok(None) => (),
            Err(error) => warn!(error = %error, "Haggle expiry could not be applied"),
        }
        if let Err(error) = self.services.effects.dispatch().await {
            return Err(worker::Error::RustError(format!(
                "Haggle effects could not complete: {error:#}"
            )));
        }
        let session = self.services.processor.load(&session_id);
        if let Ok(session) = session
            && session.lifecycle() == HaggleLifecycle::Active
            && let Ok(deadline) = DateTime::parse_from_rfc3339(&session.initialization().expires_at)
        {
            self.state
                .storage()
                .set_alarm(deadline.with_timezone(&Utc).timestamp_millis())
                .await?;
        }
        Response::empty()
    }
}

impl HaggleSessionDurableObject {
    fn query(&self, query: HaggleSessionQuery, user: &User) -> Result<Response> {
        let (session_id, merchant_agreement) = match query {
            HaggleSessionQuery::GetOwnerHaggle { session_id, .. }
            | HaggleSessionQuery::GetCustomerHaggle { session_id, .. } => (session_id, None),
            HaggleSessionQuery::GetMerchantAgreement {
                organisation_id,
                session_id,
                agreement_id,
            } => (session_id, Some((organisation_id, agreement_id))),
            HaggleSessionQuery::ListOwnerHaggles { .. } => {
                return Response::error("Owner inbox queries belong to the organisation", 400);
            }
        };
        let session = match self.services.processor.load(&session_id) {
            Ok(session) => session,
            Err(error) => return Ok(error.into()),
        };
        if let Some((organisation_id, agreement_id)) = merchant_agreement {
            if !is_internal(user) || session.initialization().organisation_id != organisation_id {
                return Ok(AppError::NotFound("Agreement not found".to_string()).into());
            }
            return match session.merchant_agreement_view(&agreement_id) {
                Ok(agreement) => Response::from_json(&agreement),
                Err(_) => Ok(AppError::NotFound("Agreement not found".to_string()).into()),
            };
        }
        match response_for(&session, user) {
            Ok(response) => Ok(response),
            Err(error) => Ok(error.into()),
        }
    }

    async fn upgrade(&self, req: Request) -> Result<Response> {
        let Ok(user) = extract_auth_context(&req) else {
            return Response::error("Authentication context is required", 401);
        };
        let session_id = req
            .url()?
            .query_pairs()
            .find_map(|(key, value)| (key == "session_id").then(|| value.into_owned()))
            .ok_or_else(|| worker::Error::RustError("Session ID is required".to_string()))?;
        let session = match self.services.processor.load(&session_id) {
            Ok(session) => session,
            Err(error) => return Ok(error.into()),
        };
        if let Err(error) = authorize_view(&session, &user) {
            return Ok(error.into());
        }
        let WebSocketPair { client, server } = WebSocketPair::new()?;
        self.state.accept_web_socket(&server);
        server.serialize_attachment(SessionAttachment {
            user: user.clone(),
            session_id,
        })?;
        send_snapshot(&server, &session, &user)?;
        info!(user_id = %user.user_id, "Haggle realtime connection opened");
        Response::from_websocket(client)
    }

    fn publish_snapshots(&self, session: &HaggleSession) {
        for socket in self.state.get_websockets() {
            let Some(attachment) = socket
                .deserialize_attachment::<SessionAttachment>()
                .ok()
                .flatten()
            else {
                continue;
            };
            if let Err(error) = send_snapshot(&socket, session, &attachment.user) {
                warn!(error = %error, "Haggle snapshot could not be delivered");
            }
        }
    }
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn is_internal(user: &User) -> bool {
    user.user_id.starts_with("lets-haggle-internal")
}

fn require_internal(user: &User) -> Result<(), AppError> {
    if !is_internal(user) {
        return Err(AppError::Forbidden(
            "This action requires an internal gateway".to_string(),
        ));
    }
    Ok(())
}

fn ensure_org(session: &HaggleSession, user: &User) -> Result<(), AppError> {
    if is_internal(user)
        || user.organisation_id.as_deref()
            == Some(session.initialization().organisation_id.as_str())
    {
        return Ok(());
    }
    Err(AppError::NotFound("Haggle session not found".to_string()))
}

fn participant(session: &HaggleSession, user: &User) -> Result<ParticipantRole, AppError> {
    if user.user_id == session.initialization().owner_user_id
        && user.organisation_id.as_deref()
            == Some(session.initialization().organisation_id.as_str())
    {
        return Ok(ParticipantRole::Owner);
    }
    let role = user.organisation_role.as_deref().unwrap_or_default();
    let token_version = role
        .strip_prefix("haggle:customer:")
        .and_then(|value| value.parse::<u64>().ok());
    if user.user_id == session.initialization().customer_participant_id
        && token_version == Some(session.customer_token_version())
    {
        return Ok(ParticipantRole::Customer);
    }
    Err(AppError::Forbidden(
        "This participant cannot access the haggle".to_string(),
    ))
}

fn authorize_view(session: &HaggleSession, user: &User) -> Result<ParticipantRole, AppError> {
    ensure_org(session, user)?;
    participant(session, user)
}

fn response_for(session: &HaggleSession, user: &User) -> Result<Response, AppError> {
    match authorize_view(session, user)? {
        ParticipantRole::Customer => Response::from_json(&session.customer_view())
            .map_err(|error| AppError::Internal(error.to_string())),
        ParticipantRole::Owner => Response::from_json(&session.owner_view())
            .map_err(|error| AppError::Internal(error.to_string())),
    }
}

fn send_snapshot(ws: &WebSocket, session: &HaggleSession, user: &User) -> Result<()> {
    match authorize_view(session, user) {
        Ok(ParticipantRole::Customer) => {
            ws.send_with_str(serde_json::to_string(&SessionRealtimeMessage::<
                CustomerHaggleView,
            >::Snapshot {
                data: session.customer_view(),
            })?)
        }
        Ok(ParticipantRole::Owner) => {
            ws.send_with_str(serde_json::to_string(&SessionRealtimeMessage::<
                OwnerHaggleView,
            >::Snapshot {
                data: session.owner_view(),
            })?)
        }
        Err(_) => Ok(()),
    }
}
