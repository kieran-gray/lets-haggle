use lets_haggle_cloud_core::{
    CustomerHaggleView, EditableItemConstraint, HaggleLifecycle, MerchantAgreementItem,
    MerchantAgreementView, OwnerEditableItemConstraint, OwnerHaggleView, ParticipantRole,
    SessionAllowedActions,
};
use lets_haggle_workers_shared::User;
use serde_json::Value;

use crate::haggle_session::{
    authorization::authorize_view,
    exceptions::AppError,
    write_side::domain::haggle_session::{
        HaggleSession, HaggleSessionError, HaggleSessionSnapshot,
    },
};

pub fn customer_view(session: &HaggleSession) -> CustomerHaggleView {
    let snapshot = session.snapshot();
    CustomerHaggleView {
        session_id: snapshot.initialization.session_id.clone(),
        session_version: snapshot.session_version,
        merchant_display_name: snapshot
            .initialization
            .public_offer
            .merchant_display_name
            .clone(),
        offer_name: snapshot.initialization.public_offer.name.clone(),
        customer_contact_display: snapshot.initialization.customer_contact_display.clone(),
        contact_address_status: "unverified".to_string(),
        lifecycle: snapshot.lifecycle,
        turn: snapshot.turn,
        current_proposal: snapshot.current_proposal.clone(),
        offer_items: snapshot.initialization.public_offer.items.clone(),
        proposal_ledger: snapshot.proposal_ledger.clone(),
        editable_constraints: snapshot
            .initialization
            .public_offer
            .items
            .iter()
            .map(|item| EditableItemConstraint {
                item_id: item.item_id.clone(),
                customer_can_remove: item.customer_can_remove,
                customer_can_change_quantity: item.customer_can_change_quantity,
                customer_can_suggest_unit_amount: item.customer_can_suggest_unit_amount,
                unit_amount_increment: snapshot
                    .initialization
                    .private_offer_configuration
                    .policy
                    .iter()
                    .find(|policy| policy.item_id == item.item_id)
                    .map(|policy| policy.unit_amount_increment)
                    .unwrap_or(1),
            })
            .collect(),
        allowed_actions: allowed_actions(&snapshot, ParticipantRole::Customer),
        agreement: snapshot.agreement,
        checkout: snapshot.checkout,
        customer_notification_status: snapshot.customer_notification_status,
        resume_link_available_at: snapshot.initialization.customer_resume_expires_at,
        session_deadline: snapshot.initialization.expires_at,
        response_expectation_hours: snapshot
            .initialization
            .public_offer
            .response_expectation_hours,
    }
}

pub fn owner_view(session: &HaggleSession) -> OwnerHaggleView {
    let snapshot = session.snapshot();
    let allowed_actions = allowed_actions(&snapshot, ParticipantRole::Owner);
    OwnerHaggleView {
        session_id: snapshot.initialization.session_id.clone(),
        session_version: snapshot.session_version,
        organisation_id: snapshot.initialization.organisation_id.clone(),
        offer_id: snapshot.initialization.offer_id.clone(),
        offer_name: snapshot.initialization.public_offer.name.clone(),
        customer_contact_display: snapshot.initialization.customer_contact_display.clone(),
        contact_address_status: "unverified".to_string(),
        lifecycle: snapshot.lifecycle,
        turn: snapshot.turn,
        current_proposal: snapshot.current_proposal.clone(),
        offer_items: snapshot.initialization.public_offer.items.clone(),
        proposal_ledger: snapshot.proposal_ledger,
        editable_constraints: snapshot
            .initialization
            .private_offer_configuration
            .policy
            .iter()
            .map(|policy| OwnerEditableItemConstraint {
                item_id: policy.item_id.clone(),
                minimum_quantity: policy.minimum_quantity,
                maximum_quantity: policy.maximum_quantity,
                minimum_unit_amount: policy.minimum_unit_amount,
                maximum_unit_amount: policy.maximum_unit_amount,
                unit_amount_increment: policy.unit_amount_increment,
            })
            .collect(),
        allowed_actions,
        agreement: snapshot.agreement,
        checkout: snapshot.checkout,
        owner_notification_status: snapshot.owner_notification_status,
        session_deadline: snapshot.initialization.expires_at,
        response_expectation_hours: snapshot
            .initialization
            .public_offer
            .response_expectation_hours,
    }
}

pub fn merchant_agreement_view(
    session: &HaggleSession,
    requested_agreement_id: &str,
) -> Result<MerchantAgreementView, HaggleSessionError> {
    let snapshot = session.snapshot();
    let agreement = snapshot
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
            let catalog = snapshot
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
    let checkout = &snapshot.initialization.private_offer_configuration.checkout;
    Ok(MerchantAgreementView {
        agreement_id: agreement.agreement_id.clone(),
        agreement_version: agreement.agreement_version,
        organisation_id: snapshot.initialization.organisation_id.clone(),
        offer_id: snapshot.initialization.offer_id.clone(),
        offer_config_version: snapshot.initialization.offer_config_version,
        session_id: snapshot.initialization.session_id.clone(),
        accepted_at: agreement.accepted_at.clone(),
        expires_at: snapshot.initialization.expires_at.clone(),
        currency: agreement.proposal.currency.clone(),
        billing_mode: agreement.proposal.billing_mode,
        billing_interval: agreement.proposal.billing_interval,
        items,
        total: agreement.proposal.total,
        terms_url: snapshot.initialization.public_offer.terms_url.clone(),
        terms_hash: agreement.terms_hash.clone(),
        checkout_mode: checkout.mode,
        stripe_connected_account_id: checkout.stripe_connected_account_id.clone(),
    })
}

pub fn participant_view(session: &HaggleSession, user: &User) -> Result<Value, AppError> {
    match authorize_view(session, user)? {
        ParticipantRole::Customer => Ok(serde_json::to_value(customer_view(session))?),
        ParticipantRole::Owner => Ok(serde_json::to_value(owner_view(session))?),
    }
}

fn allowed_actions(
    snapshot: &HaggleSessionSnapshot,
    role: ParticipantRole,
) -> SessionAllowedActions {
    let active_turn = snapshot.lifecycle == HaggleLifecycle::Active && snapshot.turn == Some(role);
    SessionAllowedActions {
        make_counterproposal: active_turn,
        accept_proposal: active_turn && snapshot.current_proposal.proposer != role,
        decline: snapshot.lifecycle == HaggleLifecycle::Active,
        close: snapshot.lifecycle != HaggleLifecycle::Active,
    }
}
