use lets_haggle_cloud_core::{
    BillingInterval, BillingMode, OfferCatalogItemSnapshot, OfferCheckoutConfiguration,
    OfferCheckoutMode, OfferConfiguration, OfferItemPolicy, ProposalInput, ProposalItemInput,
    PublicOfferItem, PublicOfferView,
};
use lets_haggle_event_sourcing_rs::apply_events;

use crate::haggle_session::read_side::read_models::haggle_session::{
    customer_view, merchant_agreement_view, owner_view,
};

use super::*;

fn initialization() -> SessionInitialization {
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
            quantity: 0,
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
            minimum_quantity: 0,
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
            quantity: 0,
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
            baseline_total: 10_000,
            terms_url: "https://example.com/terms".into(),
            response_expectation_hours: 24,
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
            terms_url: "https://example.com/terms".into(),
            response_expectation_hours: 24,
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

fn stripe_hosted_agreed() -> HaggleSession {
    let mut initialization = initialization();
    initialization.public_offer.checkout_mode = OfferCheckoutMode::StripeHosted;
    initialization.private_offer_configuration.checkout = OfferCheckoutConfiguration {
        mode: OfferCheckoutMode::StripeHosted,
        stripe_connection_id: Some(uuid::Uuid::now_v7()),
        stripe_connected_account_id: Some("acct_123".into()),
        success_url: Some("https://merchant.example/checkout/success".into()),
        cancel_url: Some("https://merchant.example/checkout/cancel".into()),
    };
    for item in &mut initialization.private_offer_configuration.catalog_snapshot {
        item.stripe_product_id = Some(format!("prod_{}", item.item_id));
    }
    let events = HaggleSession::handle_command(
        None,
        HaggleSessionDomainCommand::Initialize(Box::new(initialization)),
    )
    .expect("initialize Stripe-hosted session");
    let session: HaggleSession =
        apply_events(None, &events).expect("initialized Stripe-hosted session");
    let current = session.current_proposal().clone();
    let events = HaggleSession::handle_command(
        Some(&session),
        HaggleSessionDomainCommand::Accept {
            aggregate_id: session.aggregate_id,
            actor: ParticipantRole::Customer,
            command_id: "accept_stripe".into(),
            expected_session_version: session.session_version,
            proposal_version: current.proposal_version,
            terms_hash: current.terms_hash,
            occurred_at: "2026-07-16T12:05:00Z".into(),
        },
    )
    .expect("accept Stripe-hosted proposal");
    apply_events(Some(session), &events).expect("agreed Stripe-hosted session")
}

#[test]
fn initialization_starts_with_the_baseline_and_keeps_add_ons_available() {
    let (session, _) = initialized();
    assert_eq!(session.current_proposal().total, 10_000);
    assert_eq!(session.current_proposal().items.len(), 1);
    assert_eq!(session.current_proposal().items[0].item_id, "seats");
    assert_eq!(session.initialization().public_offer.items.len(), 2);
}

#[test]
fn customer_constraints_expose_the_increment_without_private_bounds() {
    let (session, _) = initialized();
    let view = serde_json::to_value(customer_view(&session)).expect("customer view");
    assert_eq!(
        view["editable_constraints"][0]["unit_amount_increment"],
        100
    );
    let serialized = view.to_string();
    assert!(!serialized.contains("minimum_unit_amount"));
    assert!(!serialized.contains("maximum_unit_amount"));
}

#[test]
fn owner_constraints_include_the_complete_editable_range() {
    let (session, _) = initialized();
    let view = serde_json::to_value(owner_view(&session)).expect("owner view");
    assert_eq!(view["editable_constraints"][0]["minimum_unit_amount"], 800);
    assert_eq!(
        view["editable_constraints"][0]["maximum_unit_amount"],
        1_200
    );
    assert_eq!(
        view["editable_constraints"][0]["unit_amount_increment"],
        100
    );
}

#[test]
fn customer_can_add_a_zero_baseline_item() {
    let (initial, _) = initialized();
    let aggregate_id = initial.aggregate_id;
    let events = HaggleSession::handle_command(
        Some(&initial),
        HaggleSessionDomainCommand::Counter {
            aggregate_id,
            actor: ParticipantRole::Customer,
            command_id: "add_support".into(),
            expected_session_version: 1,
            based_on_proposal_version: 1,
            proposal: ProposalInput {
                items: vec![
                    ProposalItemInput {
                        item_id: "seats".into(),
                        included: true,
                        quantity: 10,
                        unit_amount: 1_000,
                    },
                    ProposalItemInput {
                        item_id: "support".into(),
                        included: true,
                        quantity: 1,
                        unit_amount: 2_000,
                    },
                ],
                note: None,
            },
            occurred_at: "2026-07-16T12:05:00Z".into(),
        },
    )
    .expect("customer adds support");
    let countered = apply_events(Some(initial), &events).expect("countered session");
    assert_eq!(countered.current_proposal().items.len(), 2);
    assert_eq!(countered.current_proposal().total, 12_000);
}

#[test]
fn notification_delivery_does_not_invalidate_a_participant_command() {
    let (initial, _) = initialized();
    let aggregate_id = initial.aggregate_id;
    let notification = HaggleSession::handle_command(
        Some(&initial),
        HaggleSessionDomainCommand::RecordNotification {
            aggregate_id,
            command_id: "customer_notification".into(),
            message_id: "message_1".into(),
            notification_kind: "customer".into(),
            accepted: true,
            reason_code: None,
            occurred_at: "2026-07-16T12:01:00Z".into(),
        },
    )
    .expect("record notification");
    let notified = apply_events(Some(initial), &notification).expect("notified session");
    assert_eq!(notified.session_version, 1);
    assert_eq!(
        notified.customer_notification_status,
        NotificationDeliveryStatus::Accepted
    );
    assert_eq!(notified.last_activity_at, "2026-07-16T12:00:00Z");

    HaggleSession::handle_command(
        Some(&notified),
        HaggleSessionDomainCommand::Counter {
            aggregate_id,
            actor: ParticipantRole::Customer,
            command_id: "counter_after_notification".into(),
            expected_session_version: 1,
            based_on_proposal_version: 1,
            proposal: customer_counter(),
            occurred_at: "2026-07-16T12:05:00Z".into(),
        },
    )
    .expect("counter after notification delivery");
}

#[test]
fn checkout_return_urls_allow_https_and_explicit_loopback_hosts() {
    assert!(is_checkout_return_url("https://merchant.example/checkout"));
    assert!(is_checkout_return_url(
        "http://localhost:8790/checkout/return"
    ));
    assert!(is_checkout_return_url("http://127.0.0.1:8790"));
    assert!(!is_checkout_return_url("http://merchant.example/checkout"));
    assert!(!is_checkout_return_url("http://localhost.example/checkout"));
}

#[test]
fn checkout_session_urls_allow_opaque_stripe_fragments_beyond_return_url_limits() {
    let checkout_url = format!(
        "https://checkout.stripe.com/c/pay/cs_test_123#{}",
        "x".repeat(700)
    );
    assert!(!is_checkout_return_url(&checkout_url));
    assert!(is_checkout_session_url(&checkout_url));
    assert!(!is_checkout_session_url(
        "http://checkout.stripe.com/c/pay/cs_test_123"
    ));
    assert!(!is_checkout_session_url(
        "https://checkout.stripe.com/c/pay/cs_test_123 bad"
    ));
    assert!(!is_checkout_session_url(&format!(
        "https://checkout.stripe.com/c/pay/{}",
        "x".repeat(2_048)
    )));
}

#[test]
fn same_checkout_attempt_can_recover_from_attention() {
    let agreed = stripe_hosted_agreed();
    let agreement_version = agreed
        .agreement
        .as_ref()
        .expect("agreement")
        .agreement_version;
    let attempt = agreed.checkout_attempt;
    let connected_account_id = agreed
        .checkout_connected_account_id
        .clone()
        .expect("connected account");
    let idempotency_key = agreed
        .checkout_idempotency_key
        .clone()
        .expect("idempotency key");
    let notification = HaggleSession::handle_command(
        Some(&agreed),
        HaggleSessionDomainCommand::RecordNotification {
            aggregate_id: agreed.aggregate_id,
            command_id: "customer_notification_after_agreement".into(),
            message_id: "message_after_agreement".into(),
            notification_kind: "customer".into(),
            accepted: true,
            reason_code: None,
            occurred_at: "2026-07-16T12:05:30Z".into(),
        },
    )
    .expect("record notification after agreement");
    let agreed = apply_events(Some(agreed), &notification).expect("notified agreement state");
    assert_eq!(agreed.session_version, agreement_version);
    let attention = HaggleSession::handle_command(
        Some(&agreed),
        HaggleSessionDomainCommand::RecordCheckoutAttention {
            aggregate_id: agreed.aggregate_id,
            command_id: "checkout_attention".into(),
            agreement_version,
            attempt,
            reason_code: "checkout_configuration".into(),
            occurred_at: "2026-07-16T12:06:00Z".into(),
        },
    )
    .expect("record Checkout attention");
    let attention = apply_events(Some(agreed), &attention).expect("Checkout attention state");
    assert_eq!(
        attention.checkout.as_ref().map(|checkout| checkout.status),
        Some(CheckoutStatus::Attention)
    );

    assert!(matches!(
        HaggleSession::handle_command(
            Some(&attention),
            HaggleSessionDomainCommand::RecordCheckoutPrepared {
                aggregate_id: attention.aggregate_id,
                command_id: "checkout_prepared_wrong_key".into(),
                agreement_version,
                attempt,
                connected_account_id: connected_account_id.clone(),
                stripe_checkout_session_id: "cs_test_123".into(),
                checkout_url: "https://checkout.stripe.com/c/pay/cs_test_123".into(),
                idempotency_key: "wrong_key".into(),
                occurred_at: "2026-07-16T12:07:00Z".into(),
            },
        ),
        Err(HaggleSessionError::CheckoutConflict("the idempotency key"))
    ));
    let checkout_url = format!(
        "https://checkout.stripe.com/c/pay/cs_test_123#{}",
        "x".repeat(700)
    );
    let prepared = HaggleSession::handle_command(
        Some(&attention),
        HaggleSessionDomainCommand::RecordCheckoutPrepared {
            aggregate_id: attention.aggregate_id,
            command_id: "checkout_prepared".into(),
            agreement_version,
            attempt,
            connected_account_id,
            stripe_checkout_session_id: "cs_test_123".into(),
            checkout_url: checkout_url.clone(),
            idempotency_key,
            occurred_at: "2026-07-16T12:07:00Z".into(),
        },
    )
    .expect("recover the same Checkout attempt");
    let ready = apply_events(Some(attention), &prepared).expect("Checkout ready state");
    assert_eq!(
        ready.checkout.as_ref().map(|checkout| checkout.status),
        Some(CheckoutStatus::Ready)
    );
    assert_eq!(
        ready.stripe_checkout_session_id.as_deref(),
        Some("cs_test_123")
    );
    assert_eq!(
        ready
            .checkout
            .as_ref()
            .and_then(|checkout| checkout.checkout_url.as_deref()),
        Some(checkout_url.as_str())
    );
    assert!(
        HaggleSession::handle_command(
            Some(&ready),
            HaggleSessionDomainCommand::RecordCheckoutAttention {
                aggregate_id: ready.aggregate_id,
                command_id: "late_checkout_attention".into(),
                agreement_version,
                attempt,
                reason_code: "checkout_configuration".into(),
                occurred_at: "2026-07-16T12:08:00Z".into(),
            },
        )
        .expect("ignore attention after Checkout is ready")
        .is_empty()
    );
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
    let manifest = merchant_agreement_view(&agreed, &agreement.agreement_id)
        .expect("merchant agreement manifest");
    assert_eq!(manifest.agreement_id, agreement.agreement_id);
    assert_eq!(manifest.total, 7_200);
    assert_eq!(manifest.checkout_mode, OfferCheckoutMode::MerchantManaged);
    assert_eq!(manifest.stripe_connected_account_id, None);
}

#[test]
fn resume_secret_rotates_once_and_exact_command_retry_is_idempotent() {
    let (initial, _) = initialized();
    let command = HaggleSessionDomainCommand::ResumeCustomer {
        aggregate_id: initial.aggregate_id,
        command_id: "resume_1".into(),
        resume_secret_hash: "resume_hash".into(),
        next_token_version: 2,
        occurred_at: "2026-07-16T12:10:00Z".into(),
    };
    let events =
        HaggleSession::handle_command(Some(&initial), command.clone()).expect("resume customer");
    let resumed = apply_events(Some(initial), &events).expect("resumed session");
    assert_eq!(resumed.customer_token_version, 2);
    assert!(
        HaggleSession::handle_command(Some(&resumed), command)
            .expect("exact command retry")
            .is_empty()
    );
    assert!(matches!(
        HaggleSession::handle_command(
            Some(&resumed),
            HaggleSessionDomainCommand::ResumeCustomer {
                aggregate_id: resumed.aggregate_id,
                command_id: "resume_2".into(),
                resume_secret_hash: "resume_hash".into(),
                next_token_version: 3,
                occurred_at: "2026-07-16T12:11:00Z".into(),
            }
        ),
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

#[test]
fn active_session_rejects_participant_commands_at_the_deadline() {
    let (initial, _) = initialized();
    let aggregate_id = initial.aggregate_id;
    let occurred_at = "2026-07-23T08:00:00-04:00".to_string();
    let commands = [
        HaggleSessionDomainCommand::Counter {
            aggregate_id,
            actor: ParticipantRole::Customer,
            command_id: "late_counter".into(),
            expected_session_version: 1,
            based_on_proposal_version: 1,
            proposal: customer_counter(),
            occurred_at: occurred_at.clone(),
        },
        HaggleSessionDomainCommand::Accept {
            aggregate_id,
            actor: ParticipantRole::Customer,
            command_id: "late_accept".into(),
            expected_session_version: 1,
            proposal_version: initial.current_proposal.proposal_version,
            terms_hash: initial.current_proposal.terms_hash.clone(),
            occurred_at: occurred_at.clone(),
        },
        HaggleSessionDomainCommand::Decline {
            aggregate_id,
            actor: ParticipantRole::Customer,
            command_id: "late_decline".into(),
            expected_session_version: 1,
            occurred_at: occurred_at.clone(),
        },
    ];

    for command in commands {
        assert!(matches!(
            HaggleSession::handle_command(Some(&initial), command),
            Err(HaggleSessionError::SessionClosed)
        ));
    }

    let events = HaggleSession::handle_command(
        Some(&initial),
        HaggleSessionDomainCommand::Expire {
            aggregate_id,
            occurred_at,
        },
    )
    .expect("expire session at the deadline");
    assert!(matches!(
        events.as_slice(),
        [HaggleSessionEvent {
            kind: HaggleSessionEventKind::Expired,
            ..
        }]
    ));
}
