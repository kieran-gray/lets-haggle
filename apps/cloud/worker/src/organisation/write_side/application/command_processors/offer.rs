use std::rc::Rc;

use lets_haggle_cloud_core::{
    BillingInterval, BillingMode, OfferCheckoutMode, OfferCommand as OfferApiCommand,
    OfferCommandResult, OfferConfiguration, StripeCatalogPrice, StripeConnectionState,
    offer_aggregate_id, stripe_catalog_aggregate_id,
};
use lets_haggle_event_sourcing_rs::{Aggregate, AggregateRepositoryTrait, apply_events};
use lets_haggle_workers_shared::User;

use crate::organisation::{
    authorization::{Action, Authorizer, resolve_principal},
    exceptions::AppError,
    offer_id::{mint_offer_id, parse_offer_id},
    write_side::domain::{
        offer::{Offer, OfferCommand},
        stripe_catalog::StripeCatalog,
        stripe_connection::StripeConnection,
    },
};

#[derive(Clone)]
pub struct OfferCommandProcessor {
    repository: Rc<dyn AggregateRepositoryTrait<Offer>>,
    stripe_connection_repository: Rc<dyn AggregateRepositoryTrait<StripeConnection>>,
    stripe_catalog_repository: Rc<dyn AggregateRepositoryTrait<StripeCatalog>>,
    authorizer: Authorizer,
}

impl OfferCommandProcessor {
    pub fn new(
        repository: Rc<dyn AggregateRepositoryTrait<Offer>>,
        stripe_connection_repository: Rc<dyn AggregateRepositoryTrait<StripeConnection>>,
        stripe_catalog_repository: Rc<dyn AggregateRepositoryTrait<StripeCatalog>>,
    ) -> Self {
        Self {
            repository,
            stripe_connection_repository,
            stripe_catalog_repository,
            authorizer: Authorizer::new(),
        }
    }

    pub fn handle_command(
        &self,
        command: OfferApiCommand,
        user: User,
    ) -> Result<OfferCommandResult, AppError> {
        let principal = resolve_principal(&user);
        self.authorizer
            .authorize(&principal, &Action::ManageOffers)?;

        let (offer_id, domain_command) = match command {
            OfferApiCommand::CreateOffer {
                organisation_id,
                mut configuration,
            } => {
                self.resolve_stripe_selection(&organisation_id, &mut configuration)?;
                let offer_id = mint_offer_id(&organisation_id)?;
                let offer_aggregate_id = offer_aggregate_id(&offer_id);
                (
                    offer_id.clone(),
                    OfferCommand::Create {
                        offer_aggregate_id,
                        offer_id,
                        organisation_id,
                        owner_user_id: user.user_id.clone(),
                        configuration,
                    },
                )
            }
            OfferApiCommand::UpdateOffer {
                organisation_id,
                offer_id,
                expected_config_version,
                mut configuration,
            } => {
                ensure_route(&offer_id, &organisation_id)?;
                self.resolve_stripe_selection(&organisation_id, &mut configuration)?;
                let offer_aggregate_id = offer_aggregate_id(&offer_id);
                (
                    offer_id.clone(),
                    OfferCommand::Update {
                        offer_aggregate_id,
                        organisation_id,
                        offer_id,
                        expected_config_version,
                        configuration,
                    },
                )
            }
            OfferApiCommand::ActivateOffer {
                organisation_id,
                offer_id,
                expected_config_version,
            } => {
                ensure_route(&offer_id, &organisation_id)?;
                let offer_aggregate_id = offer_aggregate_id(&offer_id);
                (
                    offer_id.clone(),
                    OfferCommand::Activate {
                        offer_aggregate_id,
                        organisation_id,
                        offer_id,
                        expected_config_version,
                    },
                )
            }
            OfferApiCommand::PauseOffer {
                organisation_id,
                offer_id,
            } => {
                ensure_route(&offer_id, &organisation_id)?;
                let offer_aggregate_id = offer_aggregate_id(&offer_id);
                (
                    offer_id.clone(),
                    OfferCommand::Pause {
                        offer_aggregate_id,
                        organisation_id,
                        offer_id,
                    },
                )
            }
        };

        let aggregate_id = domain_command.aggregate_id().to_string();
        let state = self.repository.load(&aggregate_id)?;
        if let Some(offer) = &state
            && offer.owner_user_id() != user.user_id
        {
            return Err(AppError::Forbidden(
                "Only the offer creator can change this offer".to_string(),
            ));
        }
        let events = Offer::handle_command(state.as_ref(), domain_command)?;
        if !events.is_empty() {
            let updated = apply_events(state, &events).ok_or_else(|| {
                AppError::Internal("Failed to rebuild offer after command".to_string())
            })?;
            self.repository.save(&updated, &events, user.user_id)?;
        }

        Ok(OfferCommandResult { offer_id })
    }

    fn resolve_stripe_selection(
        &self,
        organisation_id: &str,
        configuration: &mut OfferConfiguration,
    ) -> Result<(), AppError> {
        if configuration.checkout.mode == OfferCheckoutMode::MerchantManaged {
            configuration.checkout.stripe_connection_id = None;
            configuration.checkout.stripe_connected_account_id = None;
            for item in &mut configuration.catalog_snapshot {
                item.stripe_catalog_price_id = None;
                item.stripe_product_id = None;
                item.stripe_price_id = None;
            }
            return Ok(());
        }

        let stripe_connection_id = configuration
            .checkout
            .stripe_connection_id
            .ok_or_else(|| AppError::BadRequest("Select a verified Stripe account".into()))?;
        let connection = self
            .stripe_connection_repository
            .load(&stripe_connection_id.to_string())?
            .ok_or_else(|| AppError::BadRequest("Select a verified Stripe account".into()))?;
        if connection.organisation_id() != organisation_id
            || connection.state() != StripeConnectionState::Active
        {
            return Err(AppError::BadRequest(
                "The selected Stripe account is not active".into(),
            ));
        }
        let stripe_account_id = connection
            .stripe_account_id()
            .ok_or_else(|| AppError::BadRequest("The Stripe account is not verified".into()))?;
        let catalog = self
            .stripe_catalog_repository
            .load(&stripe_catalog_aggregate_id(stripe_connection_id).to_string())?
            .ok_or_else(|| AppError::BadRequest("Refresh the Stripe catalog first".into()))?;
        if catalog.organisation_id() != organisation_id
            || catalog.stripe_connection_id() != stripe_connection_id
            || catalog.stripe_account_id() != stripe_account_id
            || catalog.prices().is_empty()
        {
            return Err(AppError::BadRequest(
                "The Stripe catalog does not match the selected account".into(),
            ));
        }

        configuration.checkout.stripe_connected_account_id = Some(stripe_account_id.to_string());
        let currency = configuration.currency.clone();
        let billing_mode = configuration.billing_mode;
        let billing_interval = configuration.billing_interval;
        for item in &mut configuration.catalog_snapshot {
            let catalog_price_id = item.stripe_catalog_price_id.ok_or_else(|| {
                AppError::BadRequest("Select a Stripe Product and Price for every item".into())
            })?;
            let price = catalog
                .prices()
                .iter()
                .find(|price| price.catalog_price_id == catalog_price_id)
                .ok_or_else(|| {
                    AppError::BadRequest(
                        "A selected Stripe Price is no longer in the catalog".into(),
                    )
                })?;
            let product = catalog
                .products()
                .iter()
                .find(|product| product.catalog_product_id == price.catalog_product_id)
                .ok_or_else(|| {
                    AppError::BadRequest(
                        "A selected Stripe Product is no longer in the catalog".into(),
                    )
                })?;
            ensure_price_matches_offer(currency.as_str(), billing_mode, billing_interval, price)?;
            if !product.active || !price.active {
                return Err(AppError::BadRequest(
                    "Every selected Stripe Product and Price must be active".into(),
                ));
            }
            let unit_amount = price.unit_amount.ok_or_else(|| {
                AppError::BadRequest("Custom Stripe Prices cannot be selected".into())
            })?;
            if unit_amount <= 0 {
                return Err(AppError::BadRequest(
                    "Every selected Stripe Price must have a positive amount".into(),
                ));
            }
            item.stripe_product_id = Some(price.stripe_product_id.clone());
            item.stripe_price_id = Some(price.stripe_price_id.clone());
            item.name.clone_from(&product.name);
            item.description.clone_from(&product.description);
            item.unit_amount = unit_amount;
        }
        Ok(())
    }
}

fn ensure_price_matches_offer(
    currency: &str,
    billing_mode: BillingMode,
    billing_interval: Option<BillingInterval>,
    price: &StripeCatalogPrice,
) -> Result<(), AppError> {
    if price.currency != currency {
        return Err(AppError::BadRequest(
            "Every Stripe Price must use the Offer currency".into(),
        ));
    }
    let cadence_matches = matches!(
        (
            billing_mode,
            billing_interval,
            price.price_type.as_str(),
            price.recurring_interval.as_deref(),
            price.recurring_interval_count,
        ),
        (BillingMode::OneTime, None, "one_time", None, None)
            | (
                BillingMode::Subscription,
                Some(BillingInterval::Month),
                "recurring",
                Some("month"),
                Some(1),
            )
            | (
                BillingMode::Subscription,
                Some(BillingInterval::Year),
                "recurring",
                Some("year"),
                Some(1),
            )
    );
    if !cadence_matches {
        return Err(AppError::BadRequest(
            "Every Stripe Price must match the Offer billing schedule".into(),
        ));
    }
    Ok(())
}

fn ensure_route(offer_id: &str, organisation_id: &str) -> Result<(), AppError> {
    let parsed = parse_offer_id(offer_id)?;
    if parsed.organisation_id != organisation_id {
        return Err(AppError::NotFound("Offer not found".to_string()));
    }
    Ok(())
}
