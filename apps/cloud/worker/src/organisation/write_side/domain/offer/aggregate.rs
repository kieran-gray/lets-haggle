use std::collections::BTreeSet;

use lets_haggle_cloud_core::{
    BillingMode, OfferCheckoutMode, OfferConfiguration, OfferLifecycle, PublicOfferItem,
    PublicOfferView,
};
use lets_haggle_event_sourcing_rs::Aggregate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    commands::OfferCommand,
    events::{OfferActivated, OfferConfigurationUpdated, OfferCreated, OfferEvent, OfferPaused},
    exceptions::OfferDomainError,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Offer {
    offer_aggregate_id: Uuid,
    offer_id: String,
    organisation_id: String,
    owner_user_id: String,
    lifecycle: OfferLifecycle,
    config_version: u64,
    configuration: OfferConfiguration,
}

impl Offer {
    pub fn offer_id(&self) -> &str {
        &self.offer_id
    }

    pub fn organisation_id(&self) -> &str {
        &self.organisation_id
    }

    pub fn owner_user_id(&self) -> &str {
        &self.owner_user_id
    }

    pub fn lifecycle(&self) -> OfferLifecycle {
        self.lifecycle
    }

    pub fn config_version(&self) -> u64 {
        self.config_version
    }

    pub fn configuration(&self) -> &OfferConfiguration {
        &self.configuration
    }

    pub fn baseline_total(&self) -> Result<i64, OfferDomainError> {
        baseline_total(&self.configuration)
    }

    pub fn public_view(&self) -> Result<Option<PublicOfferView>, OfferDomainError> {
        if self.lifecycle != OfferLifecycle::Active {
            return Ok(None);
        }
        let items = self
            .configuration
            .catalog_snapshot
            .iter()
            .map(|item| {
                let policy = self
                    .configuration
                    .policy
                    .iter()
                    .find(|policy| policy.item_id == item.item_id)
                    .ok_or_else(|| {
                        OfferDomainError::InvalidCommand("Offer policy is incomplete".to_string())
                    })?;
                Ok(PublicOfferItem {
                    item_id: item.item_id.clone(),
                    name: item.name.clone(),
                    description: item.description.clone(),
                    unit_amount: item.unit_amount,
                    quantity: item.quantity,
                    required: item.required,
                    customer_can_remove: policy.customer_can_remove,
                    customer_can_change_quantity: policy.minimum_quantity.max(1)
                        != policy.maximum_quantity,
                    customer_can_suggest_unit_amount: policy.customer_can_suggest_unit_amount,
                })
            })
            .collect::<Result<Vec<_>, OfferDomainError>>()?;
        Ok(Some(PublicOfferView {
            offer_id: self.offer_id.clone(),
            config_version: self.config_version,
            name: self.configuration.name.clone(),
            merchant_display_name: self.configuration.merchant_display_name.clone(),
            currency: self.configuration.currency.clone(),
            billing_mode: self.configuration.billing_mode,
            billing_interval: self.configuration.billing_interval,
            checkout_mode: self.configuration.checkout.mode,
            items,
            baseline_total: self.baseline_total()?,
            terms_version: self.configuration.terms_version.clone(),
            terms_url: self.configuration.terms_url.clone(),
            response_expectation_hours: self.configuration.response_expectation_hours,
        }))
    }

    fn from_created(event: &OfferCreated) -> Self {
        Self {
            offer_aggregate_id: event.offer_aggregate_id,
            offer_id: event.offer_id.clone(),
            organisation_id: event.organisation_id.clone(),
            owner_user_id: event.owner_user_id.clone(),
            lifecycle: OfferLifecycle::Draft,
            config_version: event.config_version,
            configuration: event.configuration.clone(),
        }
    }
}

impl Aggregate for Offer {
    const AGGREGATE_TYPE: &'static str = "offer";

    type Command = OfferCommand;
    type Error = OfferDomainError;
    type Event = OfferEvent;

    fn aggregate_id(&self) -> String {
        self.offer_aggregate_id.to_string()
    }

    fn apply(&mut self, event: &Self::Event) {
        match event {
            OfferEvent::OfferCreated(event) => {
                self.offer_aggregate_id = event.offer_aggregate_id;
                self.offer_id.clone_from(&event.offer_id);
                self.organisation_id.clone_from(&event.organisation_id);
                self.owner_user_id.clone_from(&event.owner_user_id);
                self.lifecycle = OfferLifecycle::Draft;
                self.config_version = event.config_version;
                self.configuration.clone_from(&event.configuration);
            }
            OfferEvent::OfferConfigurationUpdated(event) => {
                self.config_version = event.config_version;
                self.configuration.clone_from(&event.configuration);
            }
            OfferEvent::OfferActivated(_) => self.lifecycle = OfferLifecycle::Active,
            OfferEvent::OfferPaused(_) => self.lifecycle = OfferLifecycle::Paused,
        }
    }

    fn handle_command(
        state: Option<&Self>,
        command: Self::Command,
    ) -> Result<Vec<Self::Event>, Self::Error> {
        match command {
            OfferCommand::Create {
                offer_aggregate_id,
                offer_id,
                organisation_id,
                owner_user_id,
                configuration,
            } => {
                if state.is_some() {
                    return Err(OfferDomainError::AlreadyExists);
                }
                validate_configuration(&configuration, false)?;
                Ok(vec![OfferEvent::OfferCreated(OfferCreated {
                    offer_aggregate_id,
                    offer_id,
                    organisation_id,
                    owner_user_id,
                    config_version: 1,
                    configuration,
                })])
            }
            OfferCommand::Update {
                offer_aggregate_id,
                organisation_id,
                offer_id,
                expected_config_version,
                configuration,
            } => {
                let offer = exists(state)?;
                ensure_identity(offer, offer_aggregate_id, &organisation_id, &offer_id)?;
                ensure_version(offer, expected_config_version)?;
                validate_configuration(&configuration, false)?;
                if offer.configuration == configuration {
                    return Ok(Vec::new());
                }
                let config_version = offer.config_version.checked_add(1).ok_or_else(|| {
                    OfferDomainError::InvalidCommand("Version limit reached".into())
                })?;
                Ok(vec![OfferEvent::OfferConfigurationUpdated(
                    OfferConfigurationUpdated {
                        offer_aggregate_id,
                        offer_id,
                        config_version,
                        configuration,
                    },
                )])
            }
            OfferCommand::Activate {
                offer_aggregate_id,
                organisation_id,
                offer_id,
                expected_config_version,
            } => {
                let offer = exists(state)?;
                ensure_identity(offer, offer_aggregate_id, &organisation_id, &offer_id)?;
                ensure_version(offer, expected_config_version)?;
                validate_configuration(&offer.configuration, true)?;
                if offer.lifecycle == OfferLifecycle::Active {
                    return Ok(Vec::new());
                }
                Ok(vec![OfferEvent::OfferActivated(OfferActivated {
                    offer_aggregate_id,
                    offer_id,
                    config_version: offer.config_version,
                })])
            }
            OfferCommand::Pause {
                offer_aggregate_id,
                organisation_id,
                offer_id,
            } => {
                let offer = exists(state)?;
                ensure_identity(offer, offer_aggregate_id, &organisation_id, &offer_id)?;
                if offer.lifecycle == OfferLifecycle::Paused {
                    return Ok(Vec::new());
                }
                Ok(vec![OfferEvent::OfferPaused(OfferPaused {
                    offer_aggregate_id,
                    offer_id,
                    config_version: offer.config_version,
                })])
            }
        }
    }

    fn from_events(events: &[Self::Event]) -> Option<Self> {
        let (first, rest) = events.split_first()?;
        let OfferEvent::OfferCreated(created) = first else {
            return None;
        };
        let mut offer = Self::from_created(created);
        for event in rest {
            if matches!(event, OfferEvent::OfferCreated(_)) {
                return None;
            }
            offer.apply(event);
        }
        Some(offer)
    }
}

fn exists(state: Option<&Offer>) -> Result<&Offer, OfferDomainError> {
    state.ok_or(OfferDomainError::NotFound)
}

fn ensure_identity(
    offer: &Offer,
    aggregate_id: Uuid,
    organisation_id: &str,
    offer_id: &str,
) -> Result<(), OfferDomainError> {
    if offer.offer_aggregate_id != aggregate_id
        || offer.organisation_id != organisation_id
        || offer.offer_id != offer_id
    {
        return Err(OfferDomainError::NotFound);
    }
    Ok(())
}

fn ensure_version(offer: &Offer, expected: u64) -> Result<(), OfferDomainError> {
    if offer.config_version != expected {
        return Err(OfferDomainError::VersionConflict);
    }
    Ok(())
}

fn validate_configuration(
    configuration: &OfferConfiguration,
    for_activation: bool,
) -> Result<(), OfferDomainError> {
    bounded_text(&configuration.name, "Offer name", 120)?;
    bounded_text(
        &configuration.merchant_display_name,
        "Merchant display name",
        120,
    )?;
    if configuration.currency.len() != 3
        || !configuration
            .currency
            .bytes()
            .all(|byte| byte.is_ascii_lowercase())
    {
        return invalid("Currency must be a three-letter lowercase code");
    }
    match configuration.billing_mode {
        BillingMode::OneTime if configuration.billing_interval.is_some() => {
            return invalid("One-time offers cannot have a billing interval");
        }
        BillingMode::Subscription if configuration.billing_interval.is_none() => {
            return invalid("Subscription offers require a billing interval");
        }
        _ => {}
    }
    validate_checkout(configuration, for_activation)?;
    if configuration.catalog_snapshot.is_empty() || configuration.catalog_snapshot.len() > 50 {
        return invalid("Offers must contain between 1 and 50 catalog items");
    }
    if configuration.policy.len() != configuration.catalog_snapshot.len() {
        return invalid("Every catalog item must have one policy");
    }

    let mut item_ids = BTreeSet::new();
    for item in &configuration.catalog_snapshot {
        bounded_text(&item.item_id, "Item ID", 120)?;
        bounded_text(&item.name, "Item name", 160)?;
        if !item_ids.insert(item.item_id.as_str()) {
            return invalid("Catalog item IDs must be unique");
        }
        if item.quantity > 10_000 {
            return invalid("Item quantity is outside the supported range");
        }
        if item.required && item.quantity == 0 {
            return invalid("A required item must have a baseline quantity");
        }
        if item.unit_amount < 0 || item.unit_amount > 100_000_000 {
            return invalid("Item amount is outside the supported range");
        }
        if item
            .description
            .as_ref()
            .is_some_and(|value| value.len() > 500)
        {
            return invalid("Item description is too long");
        }
    }

    let mut policy_ids = BTreeSet::new();
    for policy in &configuration.policy {
        if !item_ids.contains(policy.item_id.as_str()) || !policy_ids.insert(&policy.item_id) {
            return invalid("Offer policy does not match the catalog snapshot");
        }
        let item = configuration
            .catalog_snapshot
            .iter()
            .find(|item| item.item_id == policy.item_id)
            .ok_or_else(|| OfferDomainError::InvalidCommand("Offer policy is incomplete".into()))?;
        if item.required && policy.customer_can_remove {
            return invalid("A required item cannot be removable");
        }
        if item.quantity == 0 && !policy.customer_can_remove {
            return invalid("A zero-quantity add-on must remain optional");
        }
        if policy.maximum_quantity == 0
            || policy.minimum_quantity > policy.maximum_quantity
            || item.quantity < policy.minimum_quantity
            || item.quantity > policy.maximum_quantity
            || policy.maximum_quantity > 10_000
        {
            return invalid("Item quantity policy does not contain the baseline quantity");
        }
        if policy.minimum_unit_amount < 0
            || policy.minimum_unit_amount > policy.maximum_unit_amount
            || item.unit_amount < policy.minimum_unit_amount
            || item.unit_amount > policy.maximum_unit_amount
            || policy.maximum_unit_amount > 100_000_000
            || policy.unit_amount_increment <= 0
            || (item.unit_amount - policy.minimum_unit_amount) % policy.unit_amount_increment != 0
        {
            return invalid("Item amount policy does not contain the baseline amount");
        }
        if policy.depends_on.iter().any(|dependency| {
            dependency == &policy.item_id || !item_ids.contains(dependency.as_str())
        }) {
            return invalid("Item policy contains an invalid dependency");
        }
    }

    if configuration.allowed_origins.len() > 20 {
        return invalid("An offer can contain at most 20 allowed origins");
    }
    let mut origins = BTreeSet::new();
    for origin in &configuration.allowed_origins {
        if !is_exact_https_origin(origin) || !origins.insert(origin) {
            return invalid("Allowed origins must be unique exact HTTPS origins");
        }
    }
    if for_activation && configuration.allowed_origins.is_empty() {
        return invalid("Add at least one allowed origin before activation");
    }
    bounded_text(&configuration.terms_version, "Terms version", 120)?;
    if !is_https_url(&configuration.terms_url) {
        return invalid("Terms URL must be an HTTPS URL");
    }
    if configuration.response_expectation_hours == 0
        || configuration.response_expectation_hours > 720
    {
        return invalid("Response expectation must be between 1 and 720 hours");
    }
    baseline_total(configuration)?;
    Ok(())
}

fn baseline_total(configuration: &OfferConfiguration) -> Result<i64, OfferDomainError> {
    configuration
        .catalog_snapshot
        .iter()
        .try_fold(0_i64, |total, item| {
            let line = item
                .unit_amount
                .checked_mul(i64::from(item.quantity))
                .ok_or_else(|| {
                    OfferDomainError::InvalidCommand("Offer total is too large".into())
                })?;
            total
                .checked_add(line)
                .ok_or_else(|| OfferDomainError::InvalidCommand("Offer total is too large".into()))
        })
}

fn validate_checkout(
    configuration: &OfferConfiguration,
    for_activation: bool,
) -> Result<(), OfferDomainError> {
    if configuration.checkout.mode != OfferCheckoutMode::StripeHosted {
        return Ok(());
    }
    if for_activation && configuration.checkout.stripe_connection_id.is_none() {
        return invalid("Stripe Checkout requires a verified Stripe connection");
    }
    let connected_account = configuration
        .checkout
        .stripe_connected_account_id
        .as_deref()
        .unwrap_or_default();
    if (!connected_account.is_empty() || for_activation)
        && (!connected_account.starts_with("acct_")
            || connected_account.len() > 255
            || !connected_account
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'))
    {
        return invalid("Stripe Checkout requires a valid connected account ID");
    }
    for (label, url) in [
        ("success", configuration.checkout.success_url.as_deref()),
        ("cancel", configuration.checkout.cancel_url.as_deref()),
    ] {
        let value = url.unwrap_or_default();
        if (!value.is_empty() || for_activation) && !is_https_url(value) {
            return invalid(&format!(
                "Stripe Checkout requires a valid HTTPS {label} URL"
            ));
        }
    }
    if for_activation
        && configuration.catalog_snapshot.iter().any(|item| {
            item.stripe_catalog_price_id.is_none()
                || item
                    .stripe_product_id
                    .as_deref()
                    .is_none_or(|value| !is_stripe_product_id(value))
                || item.unit_amount <= 0
        })
    {
        return invalid(
            "Every Stripe Checkout item requires a connected Product ID and positive amount",
        );
    }
    Ok(())
}

fn bounded_text(value: &str, label: &str, maximum: usize) -> Result<(), OfferDomainError> {
    if value.trim().is_empty() || value.len() > maximum {
        return invalid(&format!(
            "{label} must be between 1 and {maximum} characters"
        ));
    }
    Ok(())
}

fn is_exact_https_origin(value: &str) -> bool {
    if let Some(authority) = value.strip_prefix("https://") {
        return !authority.is_empty()
            && !authority.contains(['/', '?', '#', '@'])
            && !authority.bytes().any(|byte| byte.is_ascii_whitespace());
    }
    let Some(authority) = value.strip_prefix("http://") else {
        return false;
    };
    if authority.contains(['/', '?', '#', '@'])
        || authority.bytes().any(|byte| byte.is_ascii_whitespace())
    {
        return false;
    }
    ["localhost", "127.0.0.1", "[::1]"].iter().any(|host| {
        authority == *host
            || authority
                .strip_prefix(&format!("{host}:"))
                .is_some_and(|port| {
                    !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit())
                })
    })
}

fn is_https_url(value: &str) -> bool {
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

fn is_stripe_product_id(value: &str) -> bool {
    value.starts_with("prod_")
        && value.len() <= 255
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn invalid<T>(message: &str) -> Result<T, OfferDomainError> {
    Err(OfferDomainError::InvalidCommand(message.to_string()))
}

#[cfg(test)]
mod tests {
    use lets_haggle_cloud_core::{
        BillingInterval, OfferCatalogItemSnapshot, OfferCheckoutConfiguration, OfferCheckoutMode,
        OfferItemPolicy,
    };

    use super::*;

    fn configuration() -> OfferConfiguration {
        OfferConfiguration {
            name: "Platform package".into(),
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
            catalog_snapshot: vec![OfferCatalogItemSnapshot {
                item_id: "itm_platform".into(),
                stripe_catalog_price_id: None,
                stripe_product_id: Some("prod_123".into()),
                stripe_price_id: Some("price_123".into()),
                name: "Platform".into(),
                description: None,
                unit_amount: 24_900,
                quantity: 1,
                required: true,
            }],
            policy: vec![OfferItemPolicy {
                item_id: "itm_platform".into(),
                customer_can_remove: false,
                minimum_quantity: 1,
                maximum_quantity: 3,
                customer_can_suggest_unit_amount: true,
                minimum_unit_amount: 19_900,
                maximum_unit_amount: 24_900,
                unit_amount_increment: 100,
                depends_on: Vec::new(),
            }],
            allowed_origins: vec!["https://example.com".into()],
            terms_version: "terms_2026_07".into(),
            terms_url: "https://example.com/terms".into(),
            response_expectation_hours: 24,
        }
    }

    #[test]
    fn localhost_is_an_explicit_origin_exception() {
        assert!(is_exact_https_origin("http://localhost:8790"));
        assert!(is_exact_https_origin("http://127.0.0.1:8790"));
        assert!(!is_exact_https_origin("http://localhost.example:8790"));
        assert!(!is_exact_https_origin("http://localhost:8790/path"));
    }

    fn create(configuration: OfferConfiguration) -> OfferCommand {
        OfferCommand::Create {
            offer_aggregate_id: Uuid::from_u128(1),
            offer_id: "ofr_live.b3Jn.AAAAAAAAAAAAAAAAAAAAAA".into(),
            organisation_id: "org".into(),
            owner_user_id: "user".into(),
            configuration,
        }
    }

    #[test]
    fn create_update_activate_and_pause_replay() {
        let events = Offer::handle_command(None, create(configuration())).unwrap();
        let offer = Offer::from_events(&events).unwrap();
        assert_eq!(offer.config_version(), 1);
        assert_eq!(offer.lifecycle(), OfferLifecycle::Draft);

        let activate = OfferCommand::Activate {
            offer_aggregate_id: Uuid::from_u128(1),
            organisation_id: "org".into(),
            offer_id: offer.offer_id().into(),
            expected_config_version: 1,
        };
        let activation = Offer::handle_command(Some(&offer), activate).unwrap();
        let active = lets_haggle_event_sourcing_rs::apply_events(Some(offer), &activation).unwrap();
        assert!(active.public_view().unwrap().is_some());

        let mut updated_configuration = active.configuration().clone();
        updated_configuration.name = "Updated platform package".into();
        let update = OfferCommand::Update {
            offer_aggregate_id: Uuid::from_u128(1),
            organisation_id: "org".into(),
            offer_id: active.offer_id().into(),
            expected_config_version: 1,
            configuration: updated_configuration,
        };
        let update_events = Offer::handle_command(Some(&active), update).unwrap();
        let active =
            lets_haggle_event_sourcing_rs::apply_events(Some(active), &update_events).unwrap();
        let public = active.public_view().unwrap().unwrap();
        assert_eq!(public.config_version, 2);
        assert_eq!(public.name, "Updated platform package");

        let pause = OfferCommand::Pause {
            offer_aggregate_id: Uuid::from_u128(1),
            organisation_id: "org".into(),
            offer_id: active.offer_id().into(),
        };
        let paused = lets_haggle_event_sourcing_rs::apply_events(
            Some(active.clone()),
            &Offer::handle_command(Some(&active), pause).unwrap(),
        )
        .unwrap();
        assert_eq!(paused.lifecycle(), OfferLifecycle::Paused);
        assert!(paused.public_view().unwrap().is_none());
    }

    #[test]
    fn rejects_stale_updates_and_baselines_outside_policy() {
        let offer =
            Offer::from_events(&Offer::handle_command(None, create(configuration())).unwrap())
                .unwrap();
        let stale = OfferCommand::Update {
            offer_aggregate_id: Uuid::from_u128(1),
            organisation_id: "org".into(),
            offer_id: offer.offer_id().into(),
            expected_config_version: 0,
            configuration: configuration(),
        };
        assert_eq!(
            Offer::handle_command(Some(&offer), stale).unwrap_err(),
            OfferDomainError::VersionConflict
        );

        let mut invalid_config = configuration();
        invalid_config.policy[0].maximum_unit_amount = 20_000;
        assert!(Offer::handle_command(None, create(invalid_config)).is_err());

        let mut misaligned_config = configuration();
        misaligned_config.policy[0].minimum_unit_amount = 19_950;
        assert!(Offer::handle_command(None, create(misaligned_config)).is_err());
    }

    #[test]
    fn add_ons_are_available_without_changing_the_baseline() {
        let mut configuration = configuration();
        configuration
            .catalog_snapshot
            .push(OfferCatalogItemSnapshot {
                item_id: "itm_support".into(),
                stripe_catalog_price_id: None,
                stripe_product_id: None,
                stripe_price_id: None,
                name: "Priority support".into(),
                description: None,
                unit_amount: 5_000,
                quantity: 0,
                required: false,
            });
        configuration.policy.push(OfferItemPolicy {
            item_id: "itm_support".into(),
            customer_can_remove: true,
            minimum_quantity: 0,
            maximum_quantity: 1,
            customer_can_suggest_unit_amount: false,
            minimum_unit_amount: 5_000,
            maximum_unit_amount: 5_000,
            unit_amount_increment: 1,
            depends_on: Vec::new(),
        });

        let offer =
            Offer::from_events(&Offer::handle_command(None, create(configuration)).unwrap())
                .unwrap();
        let activation = Offer::handle_command(
            Some(&offer),
            OfferCommand::Activate {
                offer_aggregate_id: Uuid::from_u128(1),
                organisation_id: "org".into(),
                offer_id: offer.offer_id().into(),
                expected_config_version: 1,
            },
        )
        .unwrap();
        let active = lets_haggle_event_sourcing_rs::apply_events(Some(offer), &activation).unwrap();
        let public = active.public_view().unwrap().unwrap();

        assert_eq!(public.baseline_total, 24_900);
        assert_eq!(public.items.len(), 2);
        assert_eq!(public.items[1].quantity, 0);
        assert!(!public.items[1].customer_can_change_quantity);
    }

    #[test]
    fn required_items_cannot_have_zero_baseline_quantity() {
        let mut invalid = configuration();
        invalid.catalog_snapshot[0].quantity = 0;
        invalid.policy[0].minimum_quantity = 0;
        assert!(Offer::handle_command(None, create(invalid)).is_err());
    }

    #[test]
    fn public_view_does_not_expose_origins_or_private_bounds() {
        let offer =
            Offer::from_events(&Offer::handle_command(None, create(configuration())).unwrap())
                .unwrap();
        let activation = Offer::handle_command(
            Some(&offer),
            OfferCommand::Activate {
                offer_aggregate_id: Uuid::from_u128(1),
                organisation_id: "org".into(),
                offer_id: offer.offer_id().into(),
                expected_config_version: 1,
            },
        )
        .unwrap();
        let active = lets_haggle_event_sourcing_rs::apply_events(Some(offer), &activation).unwrap();
        let serialized = serde_json::to_string(&active.public_view().unwrap()).unwrap();
        assert!(!serialized.contains("allowed_origins"));
        assert!(!serialized.contains("minimum_unit_amount"));
        assert!(!serialized.contains("price_123"));
    }
}
