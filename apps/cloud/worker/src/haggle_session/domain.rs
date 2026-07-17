use std::{collections::BTreeSet, error::Error, fmt};

use lets_haggle_cloud_core::{
    Agreement, CheckoutHandoff, CheckoutStatus, CustomerHaggleView, EditableItemConstraint,
    HaggleLifecycle, MerchantAgreementItem, MerchantAgreementView, NotificationDeliveryStatus,
    OfferCheckoutMode, OwnerHaggleView, ParticipantRole, Proposal, ProposalInput, ProposalItem,
    SessionAllowedActions, SessionInitialization, agreement_id, haggle_session_aggregate_id,
};
use lets_haggle_event_sourcing_rs::{Aggregate, Event};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Debug)]
pub enum HaggleSessionError {
    AlreadyExists,
    NotFound,
    Forbidden,
    IdentityMismatch,
    VersionConflict,
    ProposalConflict,
    SessionClosed,
    InvalidProposal(String),
    InvalidResumeSecret,
}

impl fmt::Display for HaggleSessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyExists => write!(formatter, "Haggle session already exists"),
            Self::NotFound => write!(formatter, "Haggle session not found"),
            Self::Forbidden => write!(formatter, "This participant cannot take that action"),
            Self::IdentityMismatch => write!(formatter, "Haggle session identity does not match"),
            Self::VersionConflict => write!(formatter, "The haggle changed. Reload and try again"),
            Self::ProposalConflict => {
                write!(formatter, "The proposal changed. Reload and try again")
            }
            Self::SessionClosed => write!(formatter, "This haggle is closed"),
            Self::InvalidProposal(message) => write!(formatter, "{message}"),
            Self::InvalidResumeSecret => {
                write!(formatter, "This resume link is no longer available")
            }
        }
    }
}

impl Error for HaggleSessionError {}

#[derive(Debug, Clone)]
pub enum HaggleSessionDomainCommand {
    Initialize(Box<SessionInitialization>),
    Counter {
        aggregate_id: Uuid,
        actor: ParticipantRole,
        command_id: String,
        expected_session_version: u64,
        based_on_proposal_version: u64,
        proposal: ProposalInput,
        occurred_at: String,
    },
    Accept {
        aggregate_id: Uuid,
        actor: ParticipantRole,
        command_id: String,
        expected_session_version: u64,
        proposal_version: u64,
        terms_hash: String,
        occurred_at: String,
    },
    Decline {
        aggregate_id: Uuid,
        actor: ParticipantRole,
        command_id: String,
        expected_session_version: u64,
        occurred_at: String,
    },
    ResumeCustomer {
        aggregate_id: Uuid,
        command_id: String,
        resume_secret_hash: String,
        next_token_version: u64,
        occurred_at: String,
    },
    RecordNotification {
        aggregate_id: Uuid,
        command_id: String,
        message_id: String,
        notification_kind: String,
        accepted: bool,
        reason_code: Option<String>,
        occurred_at: String,
    },
    RecordCheckoutPrepared {
        aggregate_id: Uuid,
        command_id: String,
        agreement_version: u64,
        attempt: u32,
        connected_account_id: String,
        stripe_checkout_session_id: String,
        checkout_url: String,
        idempotency_key: String,
        occurred_at: String,
    },
    RecordCheckoutAttention {
        aggregate_id: Uuid,
        command_id: String,
        agreement_version: u64,
        attempt: u32,
        reason_code: String,
        occurred_at: String,
    },
    Expire {
        aggregate_id: Uuid,
        occurred_at: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum HaggleSessionEventKind {
    Initialized,
    CounterProposed {
        proposal: Proposal,
    },
    ProposalAccepted {
        agreement: Agreement,
    },
    Declined {
        by: ParticipantRole,
    },
    CustomerResumed {
        token_version: u64,
    },
    NotificationDeliveryRecorded {
        message_id: String,
        notification_kind: String,
        accepted: bool,
        reason_code: Option<String>,
    },
    CheckoutPrepared {
        stripe_checkout_session_id: String,
        attempt: u32,
    },
    CheckoutAttentionRequired {
        reason_code: String,
        attempt: u32,
    },
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HaggleSessionSnapshot {
    pub aggregate_id: Uuid,
    pub initialization: SessionInitialization,
    pub session_version: u64,
    pub lifecycle: HaggleLifecycle,
    pub turn: Option<ParticipantRole>,
    pub current_proposal: Proposal,
    pub proposal_ledger: Vec<Proposal>,
    pub agreement: Option<Agreement>,
    pub checkout: Option<CheckoutHandoff>,
    pub checkout_attempt: u32,
    pub checkout_connected_account_id: Option<String>,
    pub stripe_checkout_session_id: Option<String>,
    pub checkout_idempotency_key: Option<String>,
    pub customer_notification_status: NotificationDeliveryStatus,
    pub owner_notification_status: NotificationDeliveryStatus,
    pub customer_token_version: u64,
    pub resume_secret_hash: Option<String>,
    pub processed_command_ids: Vec<String>,
    pub last_activity_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HaggleSessionEvent {
    pub aggregate_id: Uuid,
    pub kind: HaggleSessionEventKind,
    pub snapshot: HaggleSessionSnapshot,
}

impl Event for HaggleSessionEvent {
    fn event_type(&self) -> &str {
        match self.kind {
            HaggleSessionEventKind::Initialized => "HaggleSessionInitialized",
            HaggleSessionEventKind::CounterProposed { .. } => "HaggleCounterProposed",
            HaggleSessionEventKind::ProposalAccepted { .. } => "HaggleProposalAccepted",
            HaggleSessionEventKind::Declined { .. } => "HaggleSessionDeclined",
            HaggleSessionEventKind::CustomerResumed { .. } => "HaggleCustomerResumed",
            HaggleSessionEventKind::NotificationDeliveryRecorded { .. } => {
                "HaggleNotificationDeliveryRecorded"
            }
            HaggleSessionEventKind::CheckoutPrepared { .. } => "HaggleCheckoutPrepared",
            HaggleSessionEventKind::CheckoutAttentionRequired { .. } => {
                "HaggleCheckoutAttentionRequired"
            }
            HaggleSessionEventKind::Expired => "HaggleSessionExpired",
        }
    }

    fn aggregate_id(&self) -> String {
        self.aggregate_id.to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaggleSession {
    aggregate_id: Uuid,
    initialization: SessionInitialization,
    session_version: u64,
    lifecycle: HaggleLifecycle,
    turn: Option<ParticipantRole>,
    current_proposal: Proposal,
    proposal_ledger: Vec<Proposal>,
    agreement: Option<Agreement>,
    checkout: Option<CheckoutHandoff>,
    checkout_attempt: u32,
    checkout_connected_account_id: Option<String>,
    stripe_checkout_session_id: Option<String>,
    checkout_idempotency_key: Option<String>,
    customer_notification_status: NotificationDeliveryStatus,
    owner_notification_status: NotificationDeliveryStatus,
    customer_token_version: u64,
    resume_secret_hash: Option<String>,
    processed_command_ids: Vec<String>,
    last_activity_at: String,
}

impl HaggleSession {
    pub fn initialization(&self) -> &SessionInitialization {
        &self.initialization
    }

    pub fn customer_token_version(&self) -> u64 {
        self.customer_token_version
    }

    pub fn lifecycle(&self) -> HaggleLifecycle {
        self.lifecycle
    }

    pub fn current_proposal(&self) -> &Proposal {
        &self.current_proposal
    }

    pub fn merchant_agreement_view(
        &self,
        requested_agreement_id: &str,
    ) -> Result<MerchantAgreementView, HaggleSessionError> {
        let agreement = self
            .agreement
            .as_ref()
            .ok_or(HaggleSessionError::NotFound)?;
        if agreement.agreement_id != requested_agreement_id {
            return Err(HaggleSessionError::NotFound);
        }
        let items = agreement
            .proposal
            .items
            .iter()
            .map(|item| {
                let catalog = self
                    .initialization
                    .private_offer_configuration
                    .catalog_snapshot
                    .iter()
                    .find(|catalog| catalog.item_id == item.item_id)
                    .ok_or(HaggleSessionError::NotFound)?;
                let line_total = item
                    .unit_amount
                    .checked_mul(i64::from(item.quantity))
                    .ok_or_else(|| {
                        HaggleSessionError::InvalidProposal(
                            "Agreement total is outside the supported range".to_string(),
                        )
                    })?;
                Ok(MerchantAgreementItem {
                    item_id: item.item_id.clone(),
                    stripe_product_id: catalog.stripe_product_id.clone(),
                    name: item.name.clone(),
                    description: item.description.clone(),
                    quantity: item.quantity,
                    unit_amount: item.unit_amount,
                    line_total,
                })
            })
            .collect::<Result<Vec<_>, HaggleSessionError>>()?;
        let checkout = &self.initialization.private_offer_configuration.checkout;
        Ok(MerchantAgreementView {
            agreement_id: agreement.agreement_id.clone(),
            agreement_version: agreement.agreement_version,
            organisation_id: self.initialization.organisation_id.clone(),
            offer_id: self.initialization.offer_id.clone(),
            session_id: self.initialization.session_id.clone(),
            accepted_at: agreement.accepted_at.clone(),
            expires_at: self.initialization.expires_at.clone(),
            currency: agreement.proposal.currency.clone(),
            billing_mode: agreement.proposal.billing_mode,
            billing_interval: agreement.proposal.billing_interval,
            items,
            total: agreement.proposal.total,
            terms_version: agreement.proposal.terms_version.clone(),
            terms_hash: agreement.terms_hash.clone(),
            checkout_mode: checkout.mode,
            stripe_connected_account_id: checkout.stripe_connected_account_id.clone(),
        })
    }

    pub fn customer_view(&self) -> CustomerHaggleView {
        CustomerHaggleView {
            session_id: self.initialization.session_id.clone(),
            session_version: self.session_version,
            merchant_display_name: self
                .initialization
                .public_offer
                .merchant_display_name
                .clone(),
            offer_name: self.initialization.public_offer.name.clone(),
            customer_contact_display: self.initialization.customer_contact_display.clone(),
            contact_address_status: "unverified".to_string(),
            lifecycle: self.lifecycle,
            turn: self.turn,
            current_proposal: self.current_proposal().clone(),
            offer_items: self.initialization.public_offer.items.clone(),
            proposal_ledger: self.proposal_ledger.clone(),
            editable_constraints: self
                .initialization
                .public_offer
                .items
                .iter()
                .map(|item| EditableItemConstraint {
                    item_id: item.item_id.clone(),
                    customer_can_remove: item.customer_can_remove,
                    customer_can_change_quantity: item.customer_can_change_quantity,
                    customer_can_suggest_unit_amount: item.customer_can_suggest_unit_amount,
                })
                .collect(),
            allowed_actions: self.allowed_actions(ParticipantRole::Customer),
            agreement: self.agreement.clone(),
            checkout: self.checkout.clone(),
            customer_notification_status: self.customer_notification_status,
            resume_link_available_at: self.initialization.customer_resume_expires_at.clone(),
            session_deadline: self.initialization.expires_at.clone(),
            response_expectation_hours: self.initialization.public_offer.response_expectation_hours,
        }
    }

    pub fn owner_view(&self) -> OwnerHaggleView {
        OwnerHaggleView {
            session_id: self.initialization.session_id.clone(),
            session_version: self.session_version,
            organisation_id: self.initialization.organisation_id.clone(),
            offer_id: self.initialization.offer_id.clone(),
            offer_name: self.initialization.public_offer.name.clone(),
            customer_contact_display: self.initialization.customer_contact_display.clone(),
            contact_address_status: "unverified".to_string(),
            lifecycle: self.lifecycle,
            turn: self.turn,
            current_proposal: self.current_proposal().clone(),
            offer_items: self.initialization.public_offer.items.clone(),
            proposal_ledger: self.proposal_ledger.clone(),
            allowed_actions: self.allowed_actions(ParticipantRole::Owner),
            agreement: self.agreement.clone(),
            checkout: self.checkout.clone(),
            owner_notification_status: self.owner_notification_status,
            session_deadline: self.initialization.expires_at.clone(),
            response_expectation_hours: self.initialization.public_offer.response_expectation_hours,
        }
    }

    fn allowed_actions(&self, role: ParticipantRole) -> SessionAllowedActions {
        let active_turn = self.lifecycle == HaggleLifecycle::Active && self.turn == Some(role);
        SessionAllowedActions {
            make_counterproposal: active_turn,
            accept_proposal: active_turn && self.current_proposal().proposer != role,
            decline: self.lifecycle == HaggleLifecycle::Active,
            close: self.lifecycle != HaggleLifecycle::Active,
        }
    }

    fn snapshot(&self) -> HaggleSessionSnapshot {
        HaggleSessionSnapshot {
            aggregate_id: self.aggregate_id,
            initialization: self.initialization.clone(),
            session_version: self.session_version,
            lifecycle: self.lifecycle,
            turn: self.turn,
            current_proposal: self.current_proposal.clone(),
            proposal_ledger: self.proposal_ledger.clone(),
            agreement: self.agreement.clone(),
            checkout: self.checkout.clone(),
            checkout_attempt: self.checkout_attempt,
            checkout_connected_account_id: self.checkout_connected_account_id.clone(),
            stripe_checkout_session_id: self.stripe_checkout_session_id.clone(),
            checkout_idempotency_key: self.checkout_idempotency_key.clone(),
            customer_notification_status: self.customer_notification_status,
            owner_notification_status: self.owner_notification_status,
            customer_token_version: self.customer_token_version,
            resume_secret_hash: self.resume_secret_hash.clone(),
            processed_command_ids: self.processed_command_ids.clone(),
            last_activity_at: self.last_activity_at.clone(),
        }
    }

    fn from_snapshot(snapshot: &HaggleSessionSnapshot) -> Self {
        Self {
            aggregate_id: snapshot.aggregate_id,
            initialization: snapshot.initialization.clone(),
            session_version: snapshot.session_version,
            lifecycle: snapshot.lifecycle,
            turn: snapshot.turn,
            current_proposal: snapshot.current_proposal.clone(),
            proposal_ledger: snapshot.proposal_ledger.clone(),
            agreement: snapshot.agreement.clone(),
            checkout: snapshot.checkout.clone(),
            checkout_attempt: snapshot.checkout_attempt,
            checkout_connected_account_id: snapshot.checkout_connected_account_id.clone(),
            stripe_checkout_session_id: snapshot.stripe_checkout_session_id.clone(),
            checkout_idempotency_key: snapshot.checkout_idempotency_key.clone(),
            customer_notification_status: snapshot.customer_notification_status,
            owner_notification_status: snapshot.owner_notification_status,
            customer_token_version: snapshot.customer_token_version,
            resume_secret_hash: snapshot.resume_secret_hash.clone(),
            processed_command_ids: snapshot.processed_command_ids.clone(),
            last_activity_at: snapshot.last_activity_at.clone(),
        }
    }

    fn event(&self, kind: HaggleSessionEventKind) -> HaggleSessionEvent {
        HaggleSessionEvent {
            aggregate_id: self.aggregate_id,
            kind,
            snapshot: self.snapshot(),
        }
    }

    fn ensure_open(&self) -> Result<(), HaggleSessionError> {
        if self.lifecycle != HaggleLifecycle::Active {
            return Err(HaggleSessionError::SessionClosed);
        }
        Ok(())
    }

    fn ensure_identity(&self, aggregate_id: Uuid) -> Result<(), HaggleSessionError> {
        if self.aggregate_id != aggregate_id {
            return Err(HaggleSessionError::IdentityMismatch);
        }
        Ok(())
    }

    fn ensure_version(&self, version: u64) -> Result<(), HaggleSessionError> {
        if self.session_version != version {
            return Err(HaggleSessionError::VersionConflict);
        }
        Ok(())
    }

    fn is_processed(&self, command_id: &str) -> bool {
        self.processed_command_ids
            .iter()
            .any(|current| current == command_id)
    }

    fn record_command(&mut self, command_id: String) {
        self.processed_command_ids.push(command_id);
        if self.processed_command_ids.len() > 256 {
            self.processed_command_ids.remove(0);
        }
    }
}

impl Aggregate for HaggleSession {
    const AGGREGATE_TYPE: &'static str = "haggle_session";

    type Event = HaggleSessionEvent;
    type Command = HaggleSessionDomainCommand;
    type Error = HaggleSessionError;

    fn aggregate_id(&self) -> String {
        self.aggregate_id.to_string()
    }

    fn apply(&mut self, event: &Self::Event) {
        *self = Self::from_snapshot(&event.snapshot);
    }

    fn handle_command(
        state: Option<&Self>,
        command: Self::Command,
    ) -> Result<Vec<Self::Event>, Self::Error> {
        match command {
            HaggleSessionDomainCommand::Initialize(initialization) => {
                let initialization = *initialization;
                if let Some(existing) = state {
                    if existing.initialization == initialization {
                        return Ok(Vec::new());
                    }
                    return Err(HaggleSessionError::AlreadyExists);
                }
                let aggregate_id = haggle_session_aggregate_id(&initialization.session_id);
                let items = initialization
                    .public_offer
                    .items
                    .iter()
                    .map(|item| ProposalItem {
                        item_id: item.item_id.clone(),
                        name: item.name.clone(),
                        description: item.description.clone(),
                        quantity: item.quantity,
                        unit_amount: item.unit_amount,
                        required: item.required,
                    })
                    .collect::<Vec<_>>();
                let proposal = proposal(
                    1,
                    None,
                    ParticipantRole::Owner,
                    items,
                    None,
                    &initialization,
                    initialization.requested_at.clone(),
                )?;
                let session = Self {
                    aggregate_id,
                    initialization: initialization.clone(),
                    session_version: 1,
                    lifecycle: HaggleLifecycle::Active,
                    turn: Some(ParticipantRole::Customer),
                    current_proposal: proposal.clone(),
                    proposal_ledger: vec![proposal],
                    agreement: None,
                    checkout: None,
                    checkout_attempt: 0,
                    checkout_connected_account_id: None,
                    stripe_checkout_session_id: None,
                    checkout_idempotency_key: None,
                    customer_notification_status: NotificationDeliveryStatus::Pending,
                    owner_notification_status: NotificationDeliveryStatus::Pending,
                    customer_token_version: 1,
                    resume_secret_hash: Some(initialization.customer_resume_secret_hash.clone()),
                    processed_command_ids: Vec::new(),
                    last_activity_at: initialization.requested_at.clone(),
                };
                Ok(vec![session.event(HaggleSessionEventKind::Initialized)])
            }
            HaggleSessionDomainCommand::Counter {
                aggregate_id,
                actor,
                command_id,
                expected_session_version,
                based_on_proposal_version,
                proposal: input,
                occurred_at,
            } => {
                let mut session = state.cloned().ok_or(HaggleSessionError::NotFound)?;
                session.ensure_identity(aggregate_id)?;
                if session.is_processed(&command_id) {
                    return Ok(Vec::new());
                }
                session.ensure_open()?;
                session.ensure_version(expected_session_version)?;
                if session.turn != Some(actor) {
                    return Err(HaggleSessionError::Forbidden);
                }
                if session.current_proposal().proposal_version != based_on_proposal_version {
                    return Err(HaggleSessionError::ProposalConflict);
                }
                let items = validate_proposal(&session, actor, &input.items)?;
                let proposal_version =
                    based_on_proposal_version.checked_add(1).ok_or_else(|| {
                        HaggleSessionError::InvalidProposal("Proposal limit reached".to_string())
                    })?;
                let next = proposal(
                    proposal_version,
                    Some(based_on_proposal_version),
                    actor,
                    items,
                    input.note,
                    &session.initialization,
                    occurred_at.clone(),
                )?;
                session.session_version =
                    session.session_version.checked_add(1).ok_or_else(|| {
                        HaggleSessionError::InvalidProposal("Session limit reached".to_string())
                    })?;
                session.turn = Some(actor.other());
                session.current_proposal = next.clone();
                session.proposal_ledger.push(next.clone());
                session.last_activity_at = occurred_at;
                match actor {
                    ParticipantRole::Customer => {
                        session.owner_notification_status = NotificationDeliveryStatus::Pending;
                    }
                    ParticipantRole::Owner => {
                        session.customer_notification_status = NotificationDeliveryStatus::Pending;
                    }
                }
                session.record_command(command_id);
                Ok(vec![session.event(
                    HaggleSessionEventKind::CounterProposed { proposal: next },
                )])
            }
            HaggleSessionDomainCommand::Accept {
                aggregate_id,
                actor,
                command_id,
                expected_session_version,
                proposal_version,
                terms_hash,
                occurred_at,
            } => {
                let mut session = state.cloned().ok_or(HaggleSessionError::NotFound)?;
                session.ensure_identity(aggregate_id)?;
                if session.is_processed(&command_id) {
                    return Ok(Vec::new());
                }
                session.ensure_open()?;
                session.ensure_version(expected_session_version)?;
                if session.turn != Some(actor) || session.current_proposal().proposer == actor {
                    return Err(HaggleSessionError::Forbidden);
                }
                let current = session.current_proposal().clone();
                if current.proposal_version != proposal_version || current.terms_hash != terms_hash
                {
                    return Err(HaggleSessionError::ProposalConflict);
                }
                let agreement = Agreement {
                    agreement_id: agreement_id(
                        &session.initialization.session_id,
                        session.session_version + 1,
                    ),
                    agreement_version: session.session_version + 1,
                    proposal: current,
                    accepted_by: actor,
                    accepted_at: occurred_at.clone(),
                    terms_hash,
                };
                session.session_version += 1;
                session.lifecycle = HaggleLifecycle::Agreed;
                session.turn = None;
                session.agreement = Some(agreement.clone());
                let checkout_configuration = session
                    .initialization
                    .private_offer_configuration
                    .checkout
                    .clone();
                session.checkout_attempt = 1;
                session.checkout = Some(match checkout_configuration.mode {
                    OfferCheckoutMode::MerchantManaged => CheckoutHandoff {
                        mode: OfferCheckoutMode::MerchantManaged,
                        status: CheckoutStatus::Ready,
                        checkout_url: None,
                        reason_code: None,
                    },
                    OfferCheckoutMode::StripeHosted if checkout_configuration_ready(&session) => {
                        let connected_account_id = checkout_configuration
                            .stripe_connected_account_id
                            .clone()
                            .ok_or_else(|| {
                                HaggleSessionError::InvalidProposal(
                                    "Checkout configuration is incomplete".to_string(),
                                )
                            })?;
                        session.checkout_connected_account_id = Some(connected_account_id.clone());
                        session.checkout_idempotency_key = Some(checkout_idempotency_key(
                            &connected_account_id,
                            &session.initialization.session_id,
                            agreement.agreement_version,
                            session.checkout_attempt,
                        ));
                        CheckoutHandoff {
                            mode: OfferCheckoutMode::StripeHosted,
                            status: CheckoutStatus::Preparing,
                            checkout_url: None,
                            reason_code: None,
                        }
                    }
                    OfferCheckoutMode::StripeHosted => CheckoutHandoff {
                        mode: OfferCheckoutMode::StripeHosted,
                        status: CheckoutStatus::Attention,
                        checkout_url: None,
                        reason_code: Some("checkout_configuration".to_string()),
                    },
                });
                session.last_activity_at = occurred_at;
                session.record_command(command_id);
                Ok(vec![session.event(
                    HaggleSessionEventKind::ProposalAccepted { agreement },
                )])
            }
            HaggleSessionDomainCommand::Decline {
                aggregate_id,
                actor,
                command_id,
                expected_session_version,
                occurred_at,
            } => {
                let mut session = state.cloned().ok_or(HaggleSessionError::NotFound)?;
                session.ensure_identity(aggregate_id)?;
                if session.is_processed(&command_id) {
                    return Ok(Vec::new());
                }
                session.ensure_open()?;
                session.ensure_version(expected_session_version)?;
                session.session_version += 1;
                session.lifecycle = HaggleLifecycle::Declined;
                session.turn = None;
                session.last_activity_at = occurred_at;
                session.record_command(command_id);
                Ok(vec![
                    session.event(HaggleSessionEventKind::Declined { by: actor }),
                ])
            }
            HaggleSessionDomainCommand::ResumeCustomer {
                aggregate_id,
                command_id,
                resume_secret_hash,
                next_token_version,
                occurred_at,
            } => {
                let mut session = state.cloned().ok_or(HaggleSessionError::NotFound)?;
                session.ensure_identity(aggregate_id)?;
                if session.resume_secret_hash.as_deref() != Some(resume_secret_hash.as_str())
                    || next_token_version <= session.customer_token_version
                    || session.lifecycle != HaggleLifecycle::Active
                    || occurred_at > session.initialization.customer_resume_expires_at
                {
                    return Err(HaggleSessionError::InvalidResumeSecret);
                }
                session.session_version += 1;
                session.customer_token_version = next_token_version;
                session.resume_secret_hash = None;
                session.last_activity_at = occurred_at;
                session.record_command(command_id);
                Ok(vec![session.event(
                    HaggleSessionEventKind::CustomerResumed {
                        token_version: next_token_version,
                    },
                )])
            }
            HaggleSessionDomainCommand::RecordNotification {
                aggregate_id,
                command_id,
                message_id,
                notification_kind,
                accepted,
                reason_code,
                occurred_at,
            } => {
                let mut session = state.cloned().ok_or(HaggleSessionError::NotFound)?;
                session.ensure_identity(aggregate_id)?;
                if session.is_processed(&command_id) {
                    return Ok(Vec::new());
                }
                let status = if accepted {
                    NotificationDeliveryStatus::Accepted
                } else {
                    NotificationDeliveryStatus::Attention
                };
                match notification_kind.as_str() {
                    "customer" => session.customer_notification_status = status,
                    "owner" => session.owner_notification_status = status,
                    _ => {
                        return Err(HaggleSessionError::InvalidProposal(
                            "Unknown notification kind".to_string(),
                        ));
                    }
                }
                session.session_version += 1;
                session.last_activity_at = occurred_at;
                session.record_command(command_id);
                Ok(vec![session.event(
                    HaggleSessionEventKind::NotificationDeliveryRecorded {
                        message_id,
                        notification_kind,
                        accepted,
                        reason_code,
                    },
                )])
            }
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
            } => {
                let mut session = state.cloned().ok_or(HaggleSessionError::NotFound)?;
                session.ensure_identity(aggregate_id)?;
                if session.is_processed(&command_id) {
                    return Ok(Vec::new());
                }
                let agreement = session
                    .agreement
                    .as_ref()
                    .ok_or(HaggleSessionError::SessionClosed)?;
                let expected = session
                    .checkout
                    .as_ref()
                    .ok_or(HaggleSessionError::SessionClosed)?;
                if session.lifecycle != HaggleLifecycle::Agreed
                    || agreement.agreement_version != agreement_version
                    || expected.mode != OfferCheckoutMode::StripeHosted
                    || expected.status != CheckoutStatus::Preparing
                    || session.checkout_attempt != attempt
                    || session.checkout_connected_account_id.as_deref()
                        != Some(connected_account_id.as_str())
                    || session.checkout_idempotency_key.as_deref() != Some(idempotency_key.as_str())
                    || !checkout_url.starts_with("https://")
                    || stripe_checkout_session_id.is_empty()
                {
                    return Err(HaggleSessionError::ProposalConflict);
                }
                session.session_version += 1;
                session.stripe_checkout_session_id = Some(stripe_checkout_session_id.clone());
                session.checkout = Some(CheckoutHandoff {
                    mode: OfferCheckoutMode::StripeHosted,
                    status: CheckoutStatus::Ready,
                    checkout_url: Some(checkout_url),
                    reason_code: None,
                });
                session.last_activity_at = occurred_at;
                session.record_command(command_id);
                Ok(vec![session.event(
                    HaggleSessionEventKind::CheckoutPrepared {
                        stripe_checkout_session_id,
                        attempt,
                    },
                )])
            }
            HaggleSessionDomainCommand::RecordCheckoutAttention {
                aggregate_id,
                command_id,
                agreement_version,
                attempt,
                reason_code,
                occurred_at,
            } => {
                let mut session = state.cloned().ok_or(HaggleSessionError::NotFound)?;
                session.ensure_identity(aggregate_id)?;
                if session.is_processed(&command_id) {
                    return Ok(Vec::new());
                }
                let agreement = session
                    .agreement
                    .as_ref()
                    .ok_or(HaggleSessionError::SessionClosed)?;
                if session.lifecycle != HaggleLifecycle::Agreed
                    || agreement.agreement_version != agreement_version
                    || session.checkout_attempt != attempt
                    || reason_code.is_empty()
                    || reason_code.len() > 120
                {
                    return Err(HaggleSessionError::ProposalConflict);
                }
                session.session_version += 1;
                session.checkout = Some(CheckoutHandoff {
                    mode: OfferCheckoutMode::StripeHosted,
                    status: CheckoutStatus::Attention,
                    checkout_url: None,
                    reason_code: Some(reason_code.clone()),
                });
                session.last_activity_at = occurred_at;
                session.record_command(command_id);
                Ok(vec![session.event(
                    HaggleSessionEventKind::CheckoutAttentionRequired {
                        reason_code,
                        attempt,
                    },
                )])
            }
            HaggleSessionDomainCommand::Expire {
                aggregate_id,
                occurred_at,
            } => {
                let mut session = state.cloned().ok_or(HaggleSessionError::NotFound)?;
                session.ensure_identity(aggregate_id)?;
                if session.lifecycle != HaggleLifecycle::Active {
                    return Ok(Vec::new());
                }
                if occurred_at < session.initialization.expires_at {
                    return Ok(Vec::new());
                }
                session.session_version += 1;
                session.lifecycle = HaggleLifecycle::Expired;
                session.turn = None;
                session.last_activity_at = occurred_at;
                Ok(vec![session.event(HaggleSessionEventKind::Expired)])
            }
        }
    }

    fn from_events(events: &[Self::Event]) -> Option<Self> {
        let (first, rest) = events.split_first()?;
        if !matches!(first.kind, HaggleSessionEventKind::Initialized) {
            return None;
        }
        let mut session = Self::from_snapshot(&first.snapshot);
        for event in rest {
            if matches!(event.kind, HaggleSessionEventKind::Initialized) {
                return None;
            }
            session.apply(event);
        }
        Some(session)
    }
}

fn validate_proposal(
    session: &HaggleSession,
    actor: ParticipantRole,
    inputs: &[lets_haggle_cloud_core::ProposalItemInput],
) -> Result<Vec<ProposalItem>, HaggleSessionError> {
    let configuration = &session.initialization.private_offer_configuration;
    if inputs.len() != configuration.catalog_snapshot.len() {
        return invalid("A proposal must include every offer item");
    }
    let mut seen = BTreeSet::new();
    let mut included = BTreeSet::new();
    let mut output = Vec::new();
    for catalog_item in &configuration.catalog_snapshot {
        let input = inputs
            .iter()
            .find(|input| input.item_id == catalog_item.item_id)
            .ok_or_else(|| {
                HaggleSessionError::InvalidProposal(
                    "Proposal item set does not match the offer".to_string(),
                )
            })?;
        if !seen.insert(input.item_id.as_str()) {
            return invalid("Proposal item IDs must be unique");
        }
        let policy = configuration
            .policy
            .iter()
            .find(|policy| policy.item_id == input.item_id)
            .ok_or_else(|| {
                HaggleSessionError::InvalidProposal("Offer policy is incomplete".to_string())
            })?;
        if !input.included {
            if catalog_item.required
                || (actor == ParticipantRole::Customer && !policy.customer_can_remove)
            {
                return invalid("A required proposal item cannot be removed");
            }
            continue;
        }
        if input.quantity < policy.minimum_quantity || input.quantity > policy.maximum_quantity {
            return invalid("A proposal quantity is outside the allowed range");
        }
        if actor == ParticipantRole::Customer
            && input.quantity != catalog_item.quantity
            && policy.minimum_quantity == policy.maximum_quantity
        {
            return invalid("A proposal quantity cannot be changed");
        }
        if input.unit_amount < policy.minimum_unit_amount
            || input.unit_amount > policy.maximum_unit_amount
            || (input.unit_amount - policy.minimum_unit_amount) % policy.unit_amount_increment != 0
        {
            return invalid("A proposal amount is outside the allowed range");
        }
        if actor == ParticipantRole::Customer
            && input.unit_amount != catalog_item.unit_amount
            && !policy.customer_can_suggest_unit_amount
        {
            return invalid("A proposal amount cannot be changed");
        }
        included.insert(input.item_id.as_str());
        output.push(ProposalItem {
            item_id: catalog_item.item_id.clone(),
            name: catalog_item.name.clone(),
            description: catalog_item.description.clone(),
            quantity: input.quantity,
            unit_amount: input.unit_amount,
            required: catalog_item.required,
        });
    }
    for item in &output {
        let policy = configuration
            .policy
            .iter()
            .find(|policy| policy.item_id == item.item_id)
            .ok_or_else(|| {
                HaggleSessionError::InvalidProposal("Offer policy is incomplete".to_string())
            })?;
        if policy
            .depends_on
            .iter()
            .any(|dependency| !included.contains(dependency.as_str()))
        {
            return invalid("A proposal item is missing a required dependency");
        }
    }
    Ok(output)
}

fn checkout_configuration_ready(session: &HaggleSession) -> bool {
    let configuration = &session.initialization.private_offer_configuration;
    let checkout = &configuration.checkout;
    checkout.stripe_connection_id.is_some()
        && checkout
            .stripe_connected_account_id
            .as_deref()
            .is_some_and(|value| value.starts_with("acct_"))
        && checkout
            .success_url
            .as_deref()
            .is_some_and(|value| value.starts_with("https://"))
        && checkout
            .cancel_url
            .as_deref()
            .is_some_and(|value| value.starts_with("https://"))
        && session.current_proposal.items.iter().all(|proposal_item| {
            configuration
                .catalog_snapshot
                .iter()
                .find(|catalog_item| catalog_item.item_id == proposal_item.item_id)
                .and_then(|catalog_item| catalog_item.stripe_product_id.as_deref())
                .is_some_and(|value| value.starts_with("prod_"))
        })
}

pub fn checkout_idempotency_key(
    connected_account_id: &str,
    session_id: &str,
    agreement_version: u64,
    attempt: u32,
) -> String {
    format!("checkout:{connected_account_id}:{session_id}:{agreement_version}:{attempt}")
}

fn proposal(
    proposal_version: u64,
    based_on_version: Option<u64>,
    proposer: ParticipantRole,
    items: Vec<ProposalItem>,
    note: Option<String>,
    initialization: &SessionInitialization,
    created_at: String,
) -> Result<Proposal, HaggleSessionError> {
    if note.as_ref().is_some_and(|value| value.len() > 1_000) {
        return invalid("Proposal note is too long");
    }
    let total = items.iter().try_fold(0_i64, |total, item| {
        let line = item
            .unit_amount
            .checked_mul(i64::from(item.quantity))
            .ok_or_else(|| {
                HaggleSessionError::InvalidProposal("Proposal total is too large".to_string())
            })?;
        total.checked_add(line).ok_or_else(|| {
            HaggleSessionError::InvalidProposal("Proposal total is too large".to_string())
        })
    })?;
    let terms_hash = hash_terms(
        &initialization.offer_id,
        initialization.offer_config_version,
        proposal_version,
        &initialization.public_offer.terms_version,
        &items,
        total,
    )?;
    Ok(Proposal {
        proposal_version,
        based_on_version,
        proposer,
        currency: initialization.public_offer.currency.clone(),
        billing_mode: initialization.public_offer.billing_mode,
        billing_interval: initialization.public_offer.billing_interval,
        items,
        total,
        note,
        terms_version: initialization.public_offer.terms_version.clone(),
        terms_hash,
        created_at,
    })
}

fn hash_terms(
    offer_id: &str,
    offer_config_version: u64,
    proposal_version: u64,
    terms_version: &str,
    items: &[ProposalItem],
    total: i64,
) -> Result<String, HaggleSessionError> {
    let canonical = serde_json::to_vec(&(
        offer_id,
        offer_config_version,
        proposal_version,
        terms_version,
        items,
        total,
    ))
    .map_err(|error| HaggleSessionError::InvalidProposal(error.to_string()))?;
    Ok(hex::encode(Sha256::digest(canonical)))
}

fn invalid<T>(message: &str) -> Result<T, HaggleSessionError> {
    Err(HaggleSessionError::InvalidProposal(message.to_string()))
}

#[cfg(test)]
mod tests {
    use lets_haggle_cloud_core::{
        BillingInterval, BillingMode, OfferCatalogItemSnapshot, OfferCheckoutConfiguration,
        OfferCheckoutMode, OfferConfiguration, OfferItemPolicy, OfferTheme, ProposalItemInput,
        PublicOfferItem, PublicOfferView,
    };
    use lets_haggle_event_sourcing_rs::apply_events;

    use super::*;

    fn initialization() -> SessionInitialization {
        let theme = OfferTheme {
            primary: "#315f73".into(),
            surface: "#fbf8f1".into(),
            text: "#24231f".into(),
            muted: "#666158".into(),
            border: "#d9d0c1".into(),
        };
        let catalog_snapshot = vec![
            OfferCatalogItemSnapshot {
                item_id: "seats".into(),
                stripe_catalog_price_id: None,
                stripe_product_id: None,
                stripe_price_id: None,
                name: "Team seats".into(),
                description: None,
                unit_amount: 1_000,
                quantity: 10,
                required: true,
            },
            OfferCatalogItemSnapshot {
                item_id: "support".into(),
                stripe_catalog_price_id: None,
                stripe_product_id: None,
                stripe_price_id: None,
                name: "Priority support".into(),
                description: None,
                unit_amount: 2_000,
                quantity: 1,
                required: false,
            },
        ];
        let policy = vec![
            OfferItemPolicy {
                item_id: "seats".into(),
                customer_can_remove: false,
                minimum_quantity: 1,
                maximum_quantity: 20,
                customer_can_suggest_unit_amount: true,
                minimum_unit_amount: 800,
                maximum_unit_amount: 1_200,
                unit_amount_increment: 100,
                depends_on: Vec::new(),
            },
            OfferItemPolicy {
                item_id: "support".into(),
                customer_can_remove: true,
                minimum_quantity: 1,
                maximum_quantity: 1,
                customer_can_suggest_unit_amount: false,
                minimum_unit_amount: 2_000,
                maximum_unit_amount: 2_000,
                unit_amount_increment: 1,
                depends_on: Vec::new(),
            },
        ];
        let public_items = vec![
            PublicOfferItem {
                item_id: "seats".into(),
                name: "Team seats".into(),
                description: None,
                unit_amount: 1_000,
                quantity: 10,
                required: true,
                customer_can_remove: false,
                customer_can_change_quantity: true,
                customer_can_suggest_unit_amount: true,
            },
            PublicOfferItem {
                item_id: "support".into(),
                name: "Priority support".into(),
                description: None,
                unit_amount: 2_000,
                quantity: 1,
                required: false,
                customer_can_remove: true,
                customer_can_change_quantity: false,
                customer_can_suggest_unit_amount: false,
            },
        ];
        SessionInitialization {
            session_id: "hgl_test.AAAAAAAAAAAAAAAAAAAAAA".into(),
            organisation_id: "org_1".into(),
            offer_id: "ofr_test.b3JnXzE.offer".into(),
            offer_config_version: 3,
            owner_user_id: "user_owner".into(),
            customer_participant_id: "cus_1".into(),
            customer_contact_email_ciphertext: "cipher".into(),
            customer_contact_display: "cu****@example.com".into(),
            customer_email_hmac: "hmac".into(),
            customer_resume_secret_ciphertext: "resume".into(),
            customer_resume_secret_hash: "resume_hash".into(),
            customer_resume_expires_at: "2026-07-16T12:30:00Z".into(),
            public_offer: PublicOfferView {
                offer_id: "ofr_test.b3JnXzE.offer".into(),
                config_version: 3,
                name: "Growth plan".into(),
                merchant_display_name: "Acme".into(),
                currency: "gbp".into(),
                billing_mode: BillingMode::Subscription,
                billing_interval: Some(BillingInterval::Month),
                checkout_mode: OfferCheckoutMode::MerchantManaged,
                items: public_items,
                baseline_total: 12_000,
                terms_version: "terms_1".into(),
                terms_url: "https://example.com/terms".into(),
                response_expectation_hours: 24,
                theme: theme.clone(),
            },
            private_offer_configuration: OfferConfiguration {
                name: "Growth plan".into(),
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
                catalog_snapshot,
                policy,
                allowed_origins: vec!["https://shop.example.com".into()],
                terms_version: "terms_1".into(),
                terms_url: "https://example.com/terms".into(),
                response_expectation_hours: 24,
                theme,
            },
            requested_at: "2026-07-16T12:00:00Z".into(),
            expires_at: "2026-07-23T12:00:00Z".into(),
        }
    }

    fn initialized() -> (HaggleSession, Vec<HaggleSessionEvent>) {
        let events = HaggleSession::handle_command(
            None,
            HaggleSessionDomainCommand::Initialize(Box::new(initialization())),
        )
        .expect("initialize session");
        let session = apply_events(None, &events).expect("initialized state");
        (session, events)
    }

    fn customer_counter() -> ProposalInput {
        ProposalInput {
            items: vec![
                ProposalItemInput {
                    item_id: "seats".into(),
                    included: true,
                    quantity: 8,
                    unit_amount: 900,
                },
                ProposalItemInput {
                    item_id: "support".into(),
                    included: false,
                    quantity: 1,
                    unit_amount: 2_000,
                },
            ],
            note: Some("Eight seats without priority support".into()),
        }
    }

    #[test]
    fn two_participants_counter_replay_and_accept_the_exact_terms() {
        let (initial, mut ledger) = initialized();
        let aggregate_id = initial.aggregate_id;
        let counter = HaggleSession::handle_command(
            Some(&initial),
            HaggleSessionDomainCommand::Counter {
                aggregate_id,
                actor: ParticipantRole::Customer,
                command_id: "counter_1".into(),
                expected_session_version: 1,
                based_on_proposal_version: 1,
                proposal: customer_counter(),
                occurred_at: "2026-07-16T12:05:00Z".into(),
            },
        )
        .expect("customer counter");
        ledger.extend(counter);
        let serialized = serde_json::to_string(&ledger).expect("serialize event ledger");
        let replayed_events: Vec<HaggleSessionEvent> =
            serde_json::from_str(&serialized).expect("deserialize event ledger");
        let replayed = HaggleSession::from_events(&replayed_events).expect("replayed session");
        assert_eq!(replayed.session_version, 2);
        assert_eq!(replayed.turn, Some(ParticipantRole::Owner));
        assert_eq!(replayed.current_proposal().total, 7_200);
        let current = replayed.current_proposal().clone();
        let accepted = HaggleSession::handle_command(
            Some(&replayed),
            HaggleSessionDomainCommand::Accept {
                aggregate_id,
                actor: ParticipantRole::Owner,
                command_id: "accept_1".into(),
                expected_session_version: 2,
                proposal_version: current.proposal_version,
                terms_hash: current.terms_hash.clone(),
                occurred_at: "2026-07-16T12:06:00Z".into(),
            },
        )
        .expect("owner acceptance");
        let agreed = apply_events(Some(replayed), &accepted).expect("agreed session");
        assert_eq!(agreed.lifecycle, HaggleLifecycle::Agreed);
        let agreement = agreed.agreement.as_ref().expect("agreement");
        assert_eq!(agreement.proposal, current);
        assert_eq!(
            agreement.agreement_id,
            format!("agr.{}.3", initialization().session_id)
        );
        assert_eq!(
            agreed.checkout,
            Some(CheckoutHandoff {
                mode: OfferCheckoutMode::MerchantManaged,
                status: CheckoutStatus::Ready,
                checkout_url: None,
                reason_code: None,
            })
        );
        let manifest = agreed
            .merchant_agreement_view(&agreement.agreement_id)
            .expect("merchant agreement manifest");
        assert_eq!(manifest.agreement_id, agreement.agreement_id);
        assert_eq!(manifest.total, 7_200);
        assert_eq!(manifest.checkout_mode, OfferCheckoutMode::MerchantManaged);
        assert_eq!(manifest.stripe_connected_account_id, None);
    }

    #[test]
    fn resume_secret_rotates_once_and_replay_is_rejected() {
        let (initial, _) = initialized();
        let command = HaggleSessionDomainCommand::ResumeCustomer {
            aggregate_id: initial.aggregate_id,
            command_id: "resume_1".into(),
            resume_secret_hash: "resume_hash".into(),
            next_token_version: 2,
            occurred_at: "2026-07-16T12:10:00Z".into(),
        };
        let events = HaggleSession::handle_command(Some(&initial), command.clone())
            .expect("resume customer");
        let resumed = apply_events(Some(initial), &events).expect("resumed session");
        assert_eq!(resumed.customer_token_version, 2);
        assert!(matches!(
            HaggleSession::handle_command(Some(&resumed), command),
            Err(HaggleSessionError::InvalidResumeSecret)
        ));
    }

    #[test]
    fn expired_resume_and_session_commands_are_terminal() {
        let (initial, _) = initialized();
        let expired_resume = HaggleSession::handle_command(
            Some(&initial),
            HaggleSessionDomainCommand::ResumeCustomer {
                aggregate_id: initial.aggregate_id,
                command_id: "resume_late".into(),
                resume_secret_hash: "resume_hash".into(),
                next_token_version: 2,
                occurred_at: "2026-07-16T12:31:00Z".into(),
            },
        );
        assert!(matches!(
            expired_resume,
            Err(HaggleSessionError::InvalidResumeSecret)
        ));
        let events = HaggleSession::handle_command(
            Some(&initial),
            HaggleSessionDomainCommand::Expire {
                aggregate_id: initial.aggregate_id,
                occurred_at: "2026-07-23T12:00:01Z".into(),
            },
        )
        .expect("expire session");
        let expired = apply_events(Some(initial), &events).expect("expired session");
        assert_eq!(expired.lifecycle, HaggleLifecycle::Expired);
        assert_eq!(expired.turn, None);
    }
}
