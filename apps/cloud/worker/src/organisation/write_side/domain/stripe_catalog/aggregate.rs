use std::collections::HashSet;

use lets_haggle_cloud_core::{
    StripeCatalogPrice, StripeCatalogProduct, StripeCatalogState, StripeEnvironment,
    stripe_catalog_price_id, stripe_catalog_product_id,
};
use lets_haggle_event_sourcing_rs::Aggregate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    commands::StripeCatalogCommand,
    events::{
        StripeCatalogEvent, StripeCatalogSyncFailed, StripeCatalogSyncRequested,
        StripeCatalogSyncSucceeded,
    },
    exceptions::StripeCatalogDomainError,
};

const MAX_CATALOG_OBJECTS: usize = 1_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripeCatalog {
    stripe_catalog_id: Uuid,
    organisation_id: String,
    stripe_connection_id: Uuid,
    environment: StripeEnvironment,
    stripe_account_id: String,
    state: StripeCatalogState,
    current_sync_id: Uuid,
    products: Vec<StripeCatalogProduct>,
    prices: Vec<StripeCatalogPrice>,
    last_error_code: Option<String>,
}

impl StripeCatalog {
    pub fn organisation_id(&self) -> &str {
        &self.organisation_id
    }

    pub fn stripe_connection_id(&self) -> Uuid {
        self.stripe_connection_id
    }

    pub fn stripe_account_id(&self) -> &str {
        &self.stripe_account_id
    }

    pub fn current_sync_id(&self) -> Uuid {
        self.current_sync_id
    }

    pub fn state(&self) -> StripeCatalogState {
        self.state
    }

    pub fn products(&self) -> &[StripeCatalogProduct] {
        &self.products
    }

    pub fn prices(&self) -> &[StripeCatalogPrice] {
        &self.prices
    }

    fn from_requested(event: &StripeCatalogSyncRequested) -> Self {
        Self {
            stripe_catalog_id: event.job.stripe_catalog_id,
            organisation_id: event.job.organisation_id.clone(),
            stripe_connection_id: event.job.stripe_connection_id,
            environment: event.job.environment,
            stripe_account_id: event.job.stripe_account_id.clone(),
            state: StripeCatalogState::Syncing,
            current_sync_id: event.job.sync_id,
            products: Vec::new(),
            prices: Vec::new(),
            last_error_code: None,
        }
    }
}

impl Aggregate for StripeCatalog {
    const AGGREGATE_TYPE: &'static str = "stripe_catalog";

    type Command = StripeCatalogCommand;
    type Error = StripeCatalogDomainError;
    type Event = StripeCatalogEvent;

    fn aggregate_id(&self) -> String {
        self.stripe_catalog_id.to_string()
    }

    fn apply(&mut self, event: &Self::Event) {
        match event {
            Self::Event::StripeCatalogSyncRequested(event) => {
                self.state = StripeCatalogState::Syncing;
                self.current_sync_id = event.job.sync_id;
                self.environment = event.job.environment;
                self.stripe_account_id
                    .clone_from(&event.job.stripe_account_id);
                self.last_error_code = None;
            }
            Self::Event::StripeCatalogSyncSucceeded(event) => {
                self.state = StripeCatalogState::Ready;
                self.products.clone_from(&event.products);
                self.prices.clone_from(&event.prices);
                self.last_error_code = None;
            }
            Self::Event::StripeCatalogSyncFailed(event) => {
                self.state = StripeCatalogState::Attention;
                self.last_error_code = Some(event.error_code.clone());
            }
        }
    }

    fn handle_command(
        state: Option<&Self>,
        command: Self::Command,
    ) -> Result<Vec<Self::Event>, Self::Error> {
        match command {
            StripeCatalogCommand::Request { job } => {
                validate_job(&job)?;
                if let Some(catalog) = state {
                    ensure_route(catalog, &job.organisation_id, job.stripe_connection_id)?;
                    if catalog.state == StripeCatalogState::Syncing {
                        return Ok(Vec::new());
                    }
                    if catalog.environment != job.environment
                        || catalog.stripe_account_id != job.stripe_account_id
                    {
                        return Err(StripeCatalogDomainError::InvalidCommand(
                            "Stripe catalog binding does not match the verified account".into(),
                        ));
                    }
                }
                Ok(vec![StripeCatalogEvent::StripeCatalogSyncRequested(
                    StripeCatalogSyncRequested { job },
                )])
            }
            StripeCatalogCommand::Complete {
                organisation_id,
                stripe_catalog_id,
                sync_id,
                mut products,
                mut prices,
            } => {
                let catalog = exists(state)?;
                ensure_route(catalog, &organisation_id, catalog.stripe_connection_id)?;
                if catalog.stripe_catalog_id != stripe_catalog_id {
                    return Err(StripeCatalogDomainError::NotFound);
                }
                if catalog.current_sync_id != sync_id
                    || catalog.state != StripeCatalogState::Syncing
                {
                    return Ok(Vec::new());
                }
                normalize_catalog_ids(catalog.stripe_connection_id, &mut products, &mut prices);
                validate_snapshot(catalog.stripe_connection_id, &products, &prices)?;
                Ok(vec![StripeCatalogEvent::StripeCatalogSyncSucceeded(
                    StripeCatalogSyncSucceeded {
                        organisation_id,
                        stripe_catalog_id,
                        stripe_connection_id: catalog.stripe_connection_id,
                        sync_id,
                        stripe_account_id: catalog.stripe_account_id.clone(),
                        products,
                        prices,
                    },
                )])
            }
            StripeCatalogCommand::Fail {
                organisation_id,
                stripe_catalog_id,
                sync_id,
                error_code,
            } => {
                let catalog = exists(state)?;
                ensure_route(catalog, &organisation_id, catalog.stripe_connection_id)?;
                if catalog.stripe_catalog_id != stripe_catalog_id {
                    return Err(StripeCatalogDomainError::NotFound);
                }
                if catalog.current_sync_id != sync_id
                    || catalog.state != StripeCatalogState::Syncing
                {
                    return Ok(Vec::new());
                }
                validate_error_code(&error_code)?;
                Ok(vec![StripeCatalogEvent::StripeCatalogSyncFailed(
                    StripeCatalogSyncFailed {
                        organisation_id,
                        stripe_catalog_id,
                        stripe_connection_id: catalog.stripe_connection_id,
                        sync_id,
                        error_code,
                    },
                )])
            }
        }
    }

    fn from_events(events: &[Self::Event]) -> Option<Self> {
        let mut state = None;
        for event in events {
            match (&mut state, event) {
                (None, StripeCatalogEvent::StripeCatalogSyncRequested(event)) => {
                    state = Some(Self::from_requested(event));
                }
                (None, _) => return None,
                (Some(catalog), event) => catalog.apply(event),
            }
        }
        state
    }
}

fn normalize_catalog_ids(
    stripe_connection_id: Uuid,
    products: &mut [StripeCatalogProduct],
    prices: &mut [StripeCatalogPrice],
) {
    for product in products {
        product.catalog_product_id =
            stripe_catalog_product_id(stripe_connection_id, &product.stripe_product_id);
    }
    for price in prices {
        price.catalog_price_id =
            stripe_catalog_price_id(stripe_connection_id, &price.stripe_price_id);
        price.catalog_product_id =
            stripe_catalog_product_id(stripe_connection_id, &price.stripe_product_id);
    }
}

fn exists(state: Option<&StripeCatalog>) -> Result<&StripeCatalog, StripeCatalogDomainError> {
    state.ok_or(StripeCatalogDomainError::NotFound)
}

fn ensure_route(
    catalog: &StripeCatalog,
    organisation_id: &str,
    stripe_connection_id: Uuid,
) -> Result<(), StripeCatalogDomainError> {
    if catalog.organisation_id != organisation_id
        || catalog.stripe_connection_id != stripe_connection_id
    {
        return Err(StripeCatalogDomainError::NotFound);
    }
    Ok(())
}

fn validate_job(
    job: &lets_haggle_cloud_core::StripeCatalogSyncJob,
) -> Result<(), StripeCatalogDomainError> {
    if job.organisation_id.trim().is_empty()
        || job.nango_connection_id.trim().is_empty()
        || !job.stripe_account_id.starts_with("acct_")
        || job.provider_config_key.is_empty()
        || job.provider_config_key.len() > 128
        || !job
            .provider_config_key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(StripeCatalogDomainError::InvalidCommand(
            "Stripe catalog synchronization binding is invalid".into(),
        ));
    }
    Ok(())
}

fn validate_snapshot(
    stripe_connection_id: Uuid,
    products: &[StripeCatalogProduct],
    prices: &[StripeCatalogPrice],
) -> Result<(), StripeCatalogDomainError> {
    if products.len() > MAX_CATALOG_OBJECTS || prices.len() > MAX_CATALOG_OBJECTS {
        return Err(StripeCatalogDomainError::InvalidCommand(
            "Stripe catalog exceeds the synchronization limit".into(),
        ));
    }
    let mut product_ids = HashSet::with_capacity(products.len());
    for product in products {
        if !product.stripe_product_id.starts_with("prod_")
            || product.catalog_product_id
                != stripe_catalog_product_id(stripe_connection_id, &product.stripe_product_id)
            || product.name.trim().is_empty()
            || product.name.chars().count() > 250
            || !product_ids.insert(product.stripe_product_id.as_str())
        {
            return Err(StripeCatalogDomainError::InvalidCommand(
                "Stripe catalog contains an invalid Product".into(),
            ));
        }
    }
    let mut price_ids = HashSet::with_capacity(prices.len());
    for price in prices {
        if !price.stripe_price_id.starts_with("price_")
            || !product_ids.contains(price.stripe_product_id.as_str())
            || price.catalog_price_id
                != stripe_catalog_price_id(stripe_connection_id, &price.stripe_price_id)
            || price.catalog_product_id
                != products
                    .iter()
                    .find(|product| product.stripe_product_id == price.stripe_product_id)
                    .map(|product| product.catalog_product_id)
                    .unwrap_or_default()
            || price.currency.len() != 3
            || !price.currency.bytes().all(|byte| byte.is_ascii_lowercase())
            || price.unit_amount.is_some_and(|amount| amount < 0)
            || !matches!(price.price_type.as_str(), "one_time" | "recurring")
            || !price_ids.insert(price.stripe_price_id.as_str())
        {
            return Err(StripeCatalogDomainError::InvalidCommand(
                "Stripe catalog contains an invalid Price".into(),
            ));
        }
    }
    Ok(())
}

fn validate_error_code(error_code: &str) -> Result<(), StripeCatalogDomainError> {
    if error_code.is_empty()
        || error_code.len() > 80
        || !error_code
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(StripeCatalogDomainError::InvalidCommand(
            "Stripe catalog error code is invalid".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lets_haggle_cloud_core::{
        StripeCatalogPrice, StripeCatalogProduct, StripeCatalogSyncJob, StripeEnvironment,
        stripe_catalog_aggregate_id,
    };

    use super::*;

    fn job() -> StripeCatalogSyncJob {
        let stripe_connection_id = Uuid::now_v7();
        StripeCatalogSyncJob {
            organisation_id: "org_test".into(),
            stripe_catalog_id: stripe_catalog_aggregate_id(stripe_connection_id),
            stripe_connection_id,
            sync_id: Uuid::now_v7(),
            environment: StripeEnvironment::Sandbox,
            provider_config_key: "stripe-app-sandbox".into(),
            nango_connection_id: "nango_connection".into(),
            stripe_account_id: "acct_test".into(),
        }
    }

    fn snapshot(
        stripe_connection_id: Uuid,
    ) -> (Vec<StripeCatalogProduct>, Vec<StripeCatalogPrice>) {
        let catalog_product_id = stripe_catalog_product_id(stripe_connection_id, "prod_test");
        (
            vec![StripeCatalogProduct {
                catalog_product_id,
                stripe_product_id: "prod_test".into(),
                name: "Platform".into(),
                description: None,
                active: true,
            }],
            vec![StripeCatalogPrice {
                catalog_price_id: stripe_catalog_price_id(stripe_connection_id, "price_test"),
                catalog_product_id,
                stripe_price_id: "price_test".into(),
                stripe_product_id: "prod_test".into(),
                active: true,
                currency: "gbp".into(),
                unit_amount: Some(24900),
                price_type: "one_time".into(),
                recurring_interval: None,
                recurring_interval_count: None,
                tax_behavior: Some("unspecified".into()),
            }],
        )
    }

    #[test]
    fn coalesces_while_syncing_and_ignores_stale_results() {
        let first = job();
        let events = StripeCatalog::handle_command(
            None,
            StripeCatalogCommand::Request { job: first.clone() },
        )
        .expect("request");
        let state = StripeCatalog::from_events(&events).expect("state");
        let mut duplicate = first.clone();
        duplicate.sync_id = Uuid::now_v7();
        assert!(
            StripeCatalog::handle_command(
                Some(&state),
                StripeCatalogCommand::Request { job: duplicate }
            )
            .expect("coalesced")
            .is_empty()
        );
        let (products, prices) = snapshot(first.stripe_connection_id);
        assert!(
            StripeCatalog::handle_command(
                Some(&state),
                StripeCatalogCommand::Complete {
                    organisation_id: first.organisation_id,
                    stripe_catalog_id: first.stripe_catalog_id,
                    sync_id: Uuid::now_v7(),
                    products,
                    prices,
                }
            )
            .expect("stale result")
            .is_empty()
        );
    }

    #[test]
    fn completes_one_atomic_snapshot() {
        let request = job();
        let requested = StripeCatalog::handle_command(
            None,
            StripeCatalogCommand::Request {
                job: request.clone(),
            },
        )
        .expect("request");
        let state = StripeCatalog::from_events(&requested).expect("state");
        let (products, prices) = snapshot(request.stripe_connection_id);
        let completed = StripeCatalog::handle_command(
            Some(&state),
            StripeCatalogCommand::Complete {
                organisation_id: request.organisation_id,
                stripe_catalog_id: request.stripe_catalog_id,
                sync_id: request.sync_id,
                products,
                prices,
            },
        )
        .expect("complete");
        let state =
            StripeCatalog::from_events(&requested.into_iter().chain(completed).collect::<Vec<_>>())
                .expect("ready");
        assert_eq!(state.state(), StripeCatalogState::Ready);
    }
}
