use std::{collections::HashSet, fmt};

use lets_haggle_cloud_core::{
    ApiCommand, StripeCatalogCommand, StripeCatalogPrice, StripeCatalogProduct,
    StripeCatalogSyncJob, StripeCatalogSyncResult, stripe_catalog_price_id,
    stripe_catalog_product_id,
};
use lets_haggle_workers_shared::{
    User,
    clients::{DoNamespace, DurableObjectCQRSClient, NangoError, WorkerNangoClient},
};
use serde::Deserialize;
use worker::Env;

use super::config::NangoConfig;

const PAGE_SIZE: usize = 100;
const MAX_OBJECTS: usize = 1_000;

#[derive(Debug)]
pub enum CatalogSyncError {
    Retryable(String),
    Terminal {
        message: String,
        reason_code: &'static str,
    },
}

impl CatalogSyncError {
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::Retryable(_))
    }

    pub fn reason_code(&self) -> Option<&'static str> {
        match self {
            Self::Retryable(_) => None,
            Self::Terminal { reason_code, .. } => Some(reason_code),
        }
    }
}

impl fmt::Display for CatalogSyncError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retryable(message) | Self::Terminal { message, .. } => {
                formatter.write_str(message)
            }
        }
    }
}

#[derive(Deserialize)]
struct StripeAccount {
    id: String,
}

#[derive(Deserialize)]
struct StripeList<T> {
    data: Vec<T>,
    has_more: bool,
}

#[derive(Deserialize)]
struct StripeProduct {
    id: String,
    name: String,
    description: Option<String>,
    active: bool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StripeProductReference {
    Id(String),
    Expanded { id: String },
}

impl StripeProductReference {
    fn id(self) -> String {
        match self {
            Self::Id(id) | Self::Expanded { id } => id,
        }
    }
}

#[derive(Deserialize)]
struct StripePrice {
    id: String,
    product: StripeProductReference,
    active: bool,
    currency: String,
    unit_amount: Option<i64>,
    #[serde(rename = "type")]
    price_type: String,
    recurring: Option<StripeRecurring>,
    tax_behavior: Option<String>,
}

#[derive(Deserialize)]
struct StripeRecurring {
    interval: String,
    interval_count: u32,
}

pub async fn consume(
    env: &Env,
    config: &NangoConfig,
    job: &StripeCatalogSyncJob,
) -> Result<(), CatalogSyncError> {
    match synchronize(config, job).await {
        Ok(result) => record_success(env, job, result).await,
        Err(error @ CatalogSyncError::Retryable(_)) => Err(error),
        Err(error @ CatalogSyncError::Terminal { .. }) => {
            let reason_code = error.reason_code().unwrap_or("catalog_unavailable");
            record_failure(env, job, reason_code).await?;
            Err(error)
        }
    }
}

async fn synchronize(
    config: &NangoConfig,
    job: &StripeCatalogSyncJob,
) -> Result<StripeCatalogSyncResult, CatalogSyncError> {
    let client =
        WorkerNangoClient::with_base_url(config.secret_key.clone(), config.api_base_url.clone());
    let account: StripeAccount = client
        .proxy_get(
            &job.provider_config_key,
            &job.nango_connection_id,
            "/v1/account",
        )
        .await
        .map_err(|error| map_nango_error(&error))?;
    if account.id != job.stripe_account_id {
        return Err(terminal(
            "Stripe catalog account does not match the verified connection",
            "stripe_account_mismatch",
        ));
    }

    let products = fetch_products(&client, job).await?;
    let product_ids = products
        .iter()
        .map(|product| product.stripe_product_id.as_str())
        .collect::<HashSet<_>>();
    let prices = fetch_prices(&client, job).await?;
    if prices
        .iter()
        .any(|price| !product_ids.contains(price.stripe_product_id.as_str()))
    {
        return Err(terminal(
            "Stripe returned a Price without its Product",
            "catalog_response",
        ));
    }
    Ok(StripeCatalogSyncResult { products, prices })
}

async fn fetch_products(
    client: &WorkerNangoClient,
    job: &StripeCatalogSyncJob,
) -> Result<Vec<StripeCatalogProduct>, CatalogSyncError> {
    let mut products = Vec::new();
    let mut starting_after = None;
    loop {
        let path = page_path("/v1/products", starting_after.as_deref());
        let page: StripeList<StripeProduct> = client
            .proxy_get(&job.provider_config_key, &job.nango_connection_id, &path)
            .await
            .map_err(|error| map_nango_error(&error))?;
        let last_id = page.data.last().map(|product| product.id.clone());
        products.extend(page.data.into_iter().map(|product| StripeCatalogProduct {
            catalog_product_id: stripe_catalog_product_id(job.stripe_connection_id, &product.id),
            stripe_product_id: product.id,
            name: product.name,
            description: product.description,
            active: product.active,
        }));
        ensure_page_bounds(products.len(), page.has_more, last_id.as_deref())?;
        if !page.has_more {
            return Ok(products);
        }
        starting_after = last_id;
    }
}

async fn fetch_prices(
    client: &WorkerNangoClient,
    job: &StripeCatalogSyncJob,
) -> Result<Vec<StripeCatalogPrice>, CatalogSyncError> {
    let mut prices = Vec::new();
    let mut starting_after = None;
    loop {
        let path = page_path("/v1/prices", starting_after.as_deref());
        let page: StripeList<StripePrice> = client
            .proxy_get(&job.provider_config_key, &job.nango_connection_id, &path)
            .await
            .map_err(|error| map_nango_error(&error))?;
        let last_id = page.data.last().map(|price| price.id.clone());
        prices.extend(page.data.into_iter().map(|price| {
            let stripe_product_id = price.product.id();
            let (recurring_interval, recurring_interval_count) = price
                .recurring
                .map(|recurring| (Some(recurring.interval), Some(recurring.interval_count)))
                .unwrap_or((None, None));
            StripeCatalogPrice {
                catalog_price_id: stripe_catalog_price_id(job.stripe_connection_id, &price.id),
                catalog_product_id: stripe_catalog_product_id(
                    job.stripe_connection_id,
                    &stripe_product_id,
                ),
                stripe_price_id: price.id,
                stripe_product_id,
                active: price.active,
                currency: price.currency,
                unit_amount: price.unit_amount,
                price_type: price.price_type,
                recurring_interval,
                recurring_interval_count,
                tax_behavior: price.tax_behavior,
            }
        }));
        ensure_page_bounds(prices.len(), page.has_more, last_id.as_deref())?;
        if !page.has_more {
            return Ok(prices);
        }
        starting_after = last_id;
    }
}

fn page_path(base: &str, starting_after: Option<&str>) -> String {
    match starting_after {
        Some(id) => format!("{base}?limit={PAGE_SIZE}&starting_after={id}"),
        None => format!("{base}?limit={PAGE_SIZE}"),
    }
}

fn ensure_page_bounds(
    count: usize,
    has_more: bool,
    last_id: Option<&str>,
) -> Result<(), CatalogSyncError> {
    if count > MAX_OBJECTS {
        return Err(terminal(
            "Stripe catalog exceeds the synchronization limit",
            "catalog_too_large",
        ));
    }
    if has_more && last_id.is_none() {
        return Err(terminal(
            "Stripe returned an invalid catalog page",
            "catalog_response",
        ));
    }
    Ok(())
}

async fn record_success(
    env: &Env,
    job: &StripeCatalogSyncJob,
    result: StripeCatalogSyncResult,
) -> Result<(), CatalogSyncError> {
    record(
        env,
        job,
        ApiCommand::StripeCatalog(StripeCatalogCommand::RecordStripeCatalogSyncSucceeded {
            organisation_id: job.organisation_id.clone(),
            stripe_catalog_id: job.stripe_catalog_id,
            sync_id: job.sync_id,
            products: result.products,
            prices: result.prices,
        }),
    )
    .await
}

async fn record_failure(
    env: &Env,
    job: &StripeCatalogSyncJob,
    error_code: &str,
) -> Result<(), CatalogSyncError> {
    record(
        env,
        job,
        ApiCommand::StripeCatalog(StripeCatalogCommand::RecordStripeCatalogSyncFailed {
            organisation_id: job.organisation_id.clone(),
            stripe_catalog_id: job.stripe_catalog_id,
            sync_id: job.sync_id,
            error_code: error_code.to_string(),
        }),
    )
    .await
}

async fn record(
    env: &Env,
    job: &StripeCatalogSyncJob,
    command: ApiCommand,
) -> Result<(), CatalogSyncError> {
    let organisation_namespace = env
        .durable_object("ORGANISATION")
        .map_err(|error| retryable(format!("Organisation binding is unavailable: {error}")))?;
    let session_namespace = env
        .durable_object("HAGGLE_SESSION")
        .map_err(|error| retryable(format!("Session binding is unavailable: {error}")))?;
    let client = DurableObjectCQRSClient::create(organisation_namespace, session_namespace);
    let mut response = client
        .send_command(
            DoNamespace::Org,
            &job.organisation_id,
            command,
            &User::internal("stripe-catalog"),
            "/api/command",
        )
        .await
        .map_err(|error| retryable(format!("Catalog result could not be recorded: {error}")))?;
    let status = response.status_code();
    if (200..300).contains(&status) {
        return Ok(());
    }
    let detail = response.text().await.unwrap_or_default();
    Err(retryable(format!(
        "Catalog result returned {status}: {detail}"
    )))
}

fn map_nango_error(error: &NangoError) -> CatalogSyncError {
    if error.is_retryable() {
        retryable(format!("Stripe catalog request can be retried: {error}"))
    } else {
        terminal(
            format!("Stripe catalog authorization needs attention: {error}"),
            "catalog_authorization",
        )
    }
}

fn retryable(message: impl Into<String>) -> CatalogSyncError {
    CatalogSyncError::Retryable(message.into())
}

fn terminal(message: impl Into<String>, reason_code: &'static str) -> CatalogSyncError {
    CatalogSyncError::Terminal {
        message: message.into(),
        reason_code,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_uses_the_last_stripe_object() {
        assert_eq!(page_path("/v1/products", None), "/v1/products?limit=100");
        assert_eq!(
            page_path("/v1/prices", Some("price_123")),
            "/v1/prices?limit=100&starting_after=price_123"
        );
    }

    #[test]
    fn empty_more_page_is_rejected() {
        assert!(ensure_page_bounds(100, true, None).is_err());
        assert!(ensure_page_bounds(100, false, None).is_ok());
    }
}
