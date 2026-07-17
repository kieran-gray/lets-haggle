use serde::{Deserialize, Serialize};

use crate::{
    BillingInterval, BillingMode, StripeCatalogPrice, StripeCatalogProduct, StripeEnvironment,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerSessionResumeJob {
    pub session_id: String,
    pub organisation_id: String,
    pub customer_contact_email_ciphertext: String,
    pub customer_resume_secret_ciphertext: String,
    pub customer_contact_display: String,
    pub offer_name: String,
    pub message_id: String,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OwnerSessionNotificationJob {
    pub session_id: String,
    pub organisation_id: String,
    pub owner_user_id: String,
    pub customer_contact_display: String,
    pub offer_name: String,
    pub total: i64,
    pub currency: String,
    pub message_id: String,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum NotificationQueueMessage {
    CustomerSessionResume(CustomerSessionResumeJob),
    OwnerSessionNotification(OwnerSessionNotificationJob),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StripeCheckoutLineItem {
    pub item_id: String,
    pub stripe_product_id: String,
    pub quantity: u32,
    pub unit_amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StripeCheckoutJob {
    pub organisation_id: String,
    pub session_id: String,
    pub agreement_id: String,
    pub agreement_version: u64,
    pub terms_hash: String,
    pub stripe_connection_id: uuid::Uuid,
    pub connected_account_id: String,
    pub billing_mode: BillingMode,
    pub billing_interval: Option<BillingInterval>,
    pub currency: String,
    pub line_items: Vec<StripeCheckoutLineItem>,
    pub success_url: String,
    pub cancel_url: String,
    pub attempt: u32,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StripeCatalogSyncJob {
    pub organisation_id: String,
    pub stripe_catalog_id: uuid::Uuid,
    pub stripe_connection_id: uuid::Uuid,
    pub sync_id: uuid::Uuid,
    pub environment: StripeEnvironment,
    pub provider_config_key: String,
    pub nango_connection_id: String,
    pub stripe_account_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StripeCatalogSyncResult {
    pub products: Vec<StripeCatalogProduct>,
    pub prices: Vec<StripeCatalogPrice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum CommerceQueueMessage {
    PrepareStripeCheckout(StripeCheckoutJob),
    SynchronizeStripeCatalog(StripeCatalogSyncJob),
}
