use serde::{Deserialize, Serialize};

use crate::{BillingInterval, BillingMode, OfferCheckoutMode, OfferConfiguration, PublicOfferView};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantRole {
    Customer,
    Owner,
}

impl ParticipantRole {
    pub fn other(self) -> Self {
        match self {
            Self::Customer => Self::Owner,
            Self::Owner => Self::Customer,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HaggleLifecycle {
    Active,
    Agreed,
    Declined,
    Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationDeliveryStatus {
    Pending,
    Accepted,
    Attention,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalItemInput {
    pub item_id: String,
    pub included: bool,
    pub quantity: u32,
    pub unit_amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalInput {
    pub items: Vec<ProposalItemInput>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalItem {
    pub item_id: String,
    pub name: String,
    pub description: Option<String>,
    pub quantity: u32,
    pub unit_amount: i64,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    pub proposal_version: u64,
    pub based_on_version: Option<u64>,
    pub proposer: ParticipantRole,
    pub currency: String,
    pub billing_mode: BillingMode,
    pub billing_interval: Option<BillingInterval>,
    pub items: Vec<ProposalItem>,
    pub total: i64,
    pub note: Option<String>,
    pub terms_version: String,
    pub terms_hash: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditableItemConstraint {
    pub item_id: String,
    pub customer_can_remove: bool,
    pub customer_can_change_quantity: bool,
    pub customer_can_suggest_unit_amount: bool,
    pub unit_amount_increment: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerEditableItemConstraint {
    pub item_id: String,
    pub minimum_quantity: u32,
    pub maximum_quantity: u32,
    pub minimum_unit_amount: i64,
    pub maximum_unit_amount: i64,
    pub unit_amount_increment: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionAllowedActions {
    pub make_counterproposal: bool,
    pub accept_proposal: bool,
    pub decline: bool,
    pub close: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckoutStatus {
    Preparing,
    Ready,
    Attention,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutHandoff {
    pub mode: OfferCheckoutMode,
    pub status: CheckoutStatus,
    pub checkout_url: Option<String>,
    pub reason_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agreement {
    pub agreement_id: String,
    pub agreement_version: u64,
    pub proposal: Proposal,
    pub accepted_by: ParticipantRole,
    pub accepted_at: String,
    pub terms_hash: String,
}

pub fn agreement_id(session_id: &str, agreement_version: u64) -> String {
    format!("agr.{session_id}.{agreement_version}")
}

pub fn parse_agreement_id(value: &str) -> Option<(String, u64)> {
    let encoded = value.strip_prefix("agr.")?;
    let (session_id, version) = encoded.rsplit_once('.')?;
    if session_id.is_empty() || session_id.len() > 256 {
        return None;
    }
    Some((session_id.to_string(), version.parse().ok()?))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MerchantAgreementItem {
    pub item_id: String,
    pub stripe_product_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub quantity: u32,
    pub unit_amount: i64,
    pub line_total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MerchantAgreementView {
    pub agreement_id: String,
    pub agreement_version: u64,
    pub organisation_id: String,
    pub offer_id: String,
    pub session_id: String,
    pub accepted_at: String,
    pub expires_at: String,
    pub currency: String,
    pub billing_mode: BillingMode,
    pub billing_interval: Option<BillingInterval>,
    pub items: Vec<MerchantAgreementItem>,
    pub total: i64,
    pub terms_version: String,
    pub terms_hash: String,
    pub checkout_mode: OfferCheckoutMode,
    pub stripe_connected_account_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionInitialization {
    pub session_id: String,
    pub organisation_id: String,
    pub offer_id: String,
    pub offer_config_version: u64,
    pub owner_user_id: String,
    pub customer_participant_id: String,
    pub customer_contact_email_ciphertext: String,
    pub customer_contact_display: String,
    pub customer_email_hmac: String,
    pub customer_resume_secret_ciphertext: String,
    pub customer_resume_secret_hash: String,
    pub customer_resume_expires_at: String,
    pub public_offer: PublicOfferView,
    pub private_offer_configuration: OfferConfiguration,
    pub requested_at: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerHaggleView {
    pub session_id: String,
    pub session_version: u64,
    pub merchant_display_name: String,
    pub offer_name: String,
    pub customer_contact_display: String,
    pub contact_address_status: String,
    pub lifecycle: HaggleLifecycle,
    pub turn: Option<ParticipantRole>,
    pub current_proposal: Proposal,
    pub offer_items: Vec<crate::PublicOfferItem>,
    pub proposal_ledger: Vec<Proposal>,
    pub editable_constraints: Vec<EditableItemConstraint>,
    pub allowed_actions: SessionAllowedActions,
    pub agreement: Option<Agreement>,
    pub checkout: Option<CheckoutHandoff>,
    pub customer_notification_status: NotificationDeliveryStatus,
    pub resume_link_available_at: String,
    pub session_deadline: String,
    pub response_expectation_hours: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerHaggleView {
    pub session_id: String,
    pub session_version: u64,
    pub organisation_id: String,
    pub offer_id: String,
    pub offer_name: String,
    pub customer_contact_display: String,
    pub contact_address_status: String,
    pub lifecycle: HaggleLifecycle,
    pub turn: Option<ParticipantRole>,
    pub current_proposal: Proposal,
    pub offer_items: Vec<crate::PublicOfferItem>,
    pub proposal_ledger: Vec<Proposal>,
    pub editable_constraints: Vec<OwnerEditableItemConstraint>,
    pub allowed_actions: SessionAllowedActions,
    pub agreement: Option<Agreement>,
    pub checkout: Option<CheckoutHandoff>,
    pub owner_notification_status: NotificationDeliveryStatus,
    pub session_deadline: String,
    pub response_expectation_hours: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerInboxRow {
    pub session_id: String,
    pub offer_id: String,
    pub offer_name: String,
    pub customer_contact_display: String,
    pub contact_address_status: String,
    pub lifecycle: HaggleLifecycle,
    pub turn: Option<ParticipantRole>,
    pub proposal_version: u64,
    pub total: i64,
    pub currency: String,
    pub session_version: u64,
    pub initialized: bool,
    pub last_activity_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerInboxView {
    pub rows: Vec<OwnerInboxRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HaggleSessionSummary {
    pub session_id: String,
    pub lifecycle: HaggleLifecycle,
    pub turn: Option<ParticipantRole>,
    pub proposal_version: u64,
    pub total: i64,
    pub currency: String,
    pub session_version: u64,
    pub last_activity_at: String,
}
