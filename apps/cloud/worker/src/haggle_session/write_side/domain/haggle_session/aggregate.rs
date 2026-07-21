use std::collections::BTreeSet;

use chrono::DateTime;
use lets_haggle_cloud_core::{
    Agreement, CheckoutHandoff, CheckoutStatus, HaggleLifecycle, NotificationDeliveryStatus,
    OfferCheckoutMode, ParticipantRole, Proposal, ProposalItem, SessionInitialization,
    agreement_id, haggle_session_aggregate_id,
};
use lets_haggle_event_sourcing_rs::Aggregate;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    commands::HaggleSessionDomainCommand,
    events::{HaggleSessionEvent, HaggleSessionEventKind, HaggleSessionSnapshot},
    exceptions::HaggleSessionError,
};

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

    pub(crate) fn snapshot(&self) -> HaggleSessionSnapshot {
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

    fn ensure_open_at(&self, occurred_at: &str) -> Result<(), HaggleSessionError> {
        self.ensure_open()?;
        if timestamp_at_or_after(occurred_at, &self.initialization.expires_at)? {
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
                    .filter(|item| item.quantity > 0)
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
                session.ensure_open_at(&occurred_at)?;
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
                session.ensure_open_at(&occurred_at)?;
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
                session.ensure_open_at(&occurred_at)?;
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
                if session.is_processed(&command_id) {
                    return Ok(Vec::new());
                }
                if session.resume_secret_hash.as_deref() != Some(resume_secret_hash.as_str())
                    || next_token_version <= session.customer_token_version
                    || session.lifecycle != HaggleLifecycle::Active
                    || timestamp_at_or_after(
                        &occurred_at,
                        &session.initialization.customer_resume_expires_at,
                    )?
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
                occurred_at: _,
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
                let conflict = if session.lifecycle != HaggleLifecycle::Agreed {
                    Some("the agreed lifecycle")
                } else if agreement.agreement_version != agreement_version {
                    Some("the agreement version")
                } else if expected.mode != OfferCheckoutMode::StripeHosted {
                    Some("the checkout mode")
                } else if !matches!(
                    expected.status,
                    CheckoutStatus::Preparing | CheckoutStatus::Attention
                ) {
                    Some("the checkout status")
                } else if session.checkout_attempt != attempt {
                    Some("the checkout attempt")
                } else if session.checkout_connected_account_id.as_deref()
                    != Some(connected_account_id.as_str())
                {
                    Some("the connected account")
                } else if session.checkout_idempotency_key.as_deref()
                    != Some(idempotency_key.as_str())
                {
                    Some("the idempotency key")
                } else if !is_checkout_session_url(&checkout_url) {
                    Some("a valid Checkout Session URL")
                } else if stripe_checkout_session_id.is_empty() {
                    Some("a Checkout Session ID")
                } else {
                    None
                };
                if let Some(field) = conflict {
                    return Err(HaggleSessionError::CheckoutConflict(field));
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
                let expected = session
                    .checkout
                    .as_ref()
                    .ok_or(HaggleSessionError::SessionClosed)?;
                if session.lifecycle != HaggleLifecycle::Agreed
                    || agreement.agreement_version != agreement_version
                    || expected.mode != OfferCheckoutMode::StripeHosted
                    || session.checkout_attempt != attempt
                    || reason_code.is_empty()
                    || reason_code.len() > 120
                {
                    return Err(HaggleSessionError::ProposalConflict);
                }
                if matches!(
                    expected.status,
                    CheckoutStatus::Ready | CheckoutStatus::Attention
                ) {
                    return Ok(Vec::new());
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
                if !timestamp_at_or_after(&occurred_at, &session.initialization.expires_at)? {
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
        if input.quantity == 0
            || input.quantity < policy.minimum_quantity
            || input.quantity > policy.maximum_quantity
        {
            return invalid("A proposal quantity is outside the allowed range");
        }
        if actor == ParticipantRole::Customer
            && input.quantity != catalog_item.quantity.max(1)
            && policy.minimum_quantity.max(1) == policy.maximum_quantity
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
            .is_some_and(is_checkout_return_url)
        && checkout
            .cancel_url
            .as_deref()
            .is_some_and(is_checkout_return_url)
        && session.current_proposal.items.iter().all(|proposal_item| {
            configuration
                .catalog_snapshot
                .iter()
                .find(|catalog_item| catalog_item.item_id == proposal_item.item_id)
                .and_then(|catalog_item| catalog_item.stripe_product_id.as_deref())
                .is_some_and(|value| value.starts_with("prod_"))
        })
}

fn is_checkout_return_url(value: &str) -> bool {
    if value.len() > 500 || value.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return false;
    }
    if value.starts_with("https://") {
        return true;
    }
    ["http://localhost", "http://127.0.0.1", "http://[::1]"]
        .iter()
        .any(|prefix| {
            value.strip_prefix(prefix).is_some_and(|rest| {
                rest.is_empty() || rest.starts_with(':') || rest.starts_with('/')
            })
        })
}

fn is_checkout_session_url(value: &str) -> bool {
    value.len() <= 2_048
        && !value.bytes().any(|byte| byte.is_ascii_whitespace())
        && value.starts_with("https://")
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
        &initialization.public_offer.terms_url,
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
        terms_hash,
        created_at,
    })
}

fn hash_terms(
    offer_id: &str,
    offer_config_version: u64,
    proposal_version: u64,
    terms_url: &str,
    items: &[ProposalItem],
    total: i64,
) -> Result<String, HaggleSessionError> {
    let canonical = serde_json::to_vec(&(
        offer_id,
        offer_config_version,
        proposal_version,
        terms_url,
        items,
        total,
    ))
    .map_err(|error| HaggleSessionError::InvalidProposal(error.to_string()))?;
    Ok(hex::encode(Sha256::digest(canonical)))
}

fn invalid<T>(message: &str) -> Result<T, HaggleSessionError> {
    Err(HaggleSessionError::InvalidProposal(message.to_string()))
}

fn timestamp_at_or_after(occurred_at: &str, deadline: &str) -> Result<bool, HaggleSessionError> {
    let occurred_at = DateTime::parse_from_rfc3339(occurred_at).map_err(|error| {
        HaggleSessionError::InvalidProposal(format!("Action timestamp is invalid: {error}"))
    })?;
    let deadline = DateTime::parse_from_rfc3339(deadline).map_err(|error| {
        HaggleSessionError::InvalidProposal(format!("Session deadline is invalid: {error}"))
    })?;
    Ok(occurred_at >= deadline)
}

#[cfg(test)]
#[path = "aggregate_tests.rs"]
mod tests;
