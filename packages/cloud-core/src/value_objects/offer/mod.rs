use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferLifecycle {
    Draft,
    Active,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BillingMode {
    OneTime,
    Subscription,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BillingInterval {
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferCheckoutMode {
    StripeHosted,
    MerchantManaged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferCheckoutConfiguration {
    pub mode: OfferCheckoutMode,
    pub stripe_connection_id: Option<Uuid>,
    pub stripe_connected_account_id: Option<String>,
    pub success_url: Option<String>,
    pub cancel_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferCatalogItemSnapshot {
    pub item_id: String,
    pub stripe_catalog_price_id: Option<Uuid>,
    pub stripe_product_id: Option<String>,
    pub stripe_price_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub unit_amount: i64,
    pub quantity: u32,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferItemPolicy {
    pub item_id: String,
    pub customer_can_remove: bool,
    pub minimum_quantity: u32,
    pub maximum_quantity: u32,
    pub customer_can_suggest_unit_amount: bool,
    pub minimum_unit_amount: i64,
    pub maximum_unit_amount: i64,
    pub unit_amount_increment: i64,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferTheme {
    pub primary: String,
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub border: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferConfiguration {
    pub name: String,
    pub merchant_display_name: String,
    pub currency: String,
    pub billing_mode: BillingMode,
    pub billing_interval: Option<BillingInterval>,
    pub checkout: OfferCheckoutConfiguration,
    pub catalog_snapshot: Vec<OfferCatalogItemSnapshot>,
    pub policy: Vec<OfferItemPolicy>,
    pub allowed_origins: Vec<String>,
    pub terms_version: String,
    pub terms_url: String,
    pub response_expectation_hours: u16,
    pub theme: OfferTheme,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicOfferItem {
    pub item_id: String,
    pub name: String,
    pub description: Option<String>,
    pub unit_amount: i64,
    pub quantity: u32,
    pub required: bool,
    pub customer_can_remove: bool,
    pub customer_can_change_quantity: bool,
    pub customer_can_suggest_unit_amount: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicOfferView {
    pub offer_id: String,
    pub config_version: u64,
    pub name: String,
    pub merchant_display_name: String,
    pub currency: String,
    pub billing_mode: BillingMode,
    pub billing_interval: Option<BillingInterval>,
    pub checkout_mode: OfferCheckoutMode,
    pub items: Vec<PublicOfferItem>,
    pub baseline_total: i64,
    pub terms_version: String,
    pub terms_url: String,
    pub response_expectation_hours: u16,
    pub theme: OfferTheme,
}
