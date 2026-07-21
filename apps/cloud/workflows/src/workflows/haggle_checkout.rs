use std::fmt;

use lets_haggle_cloud_core::{
    ApiCommand, ApiQuery, BillingInterval, BillingMode, HaggleSessionCommand, StripeCheckoutJob,
    StripeConnectionQuery, StripeConnectionState,
};
use lets_haggle_workers_shared::{
    User,
    clients::{
        ConnectedCheckoutLineItem, ConnectedCheckoutRequest, DoNamespace, DurableObjectCQRSClient,
        StripeError, WorkerStripeClient,
    },
};
use serde::Deserialize;
use worker::Env;

use super::config::NangoConfig;

#[derive(Deserialize)]
struct CheckoutStripeConnection {
    stripe_connection_id: uuid::Uuid,
    state: StripeConnectionState,
    provider_config_key: Option<String>,
    nango_connection_id: Option<String>,
    stripe_account_id: Option<String>,
}

struct CheckoutStripeBinding {
    provider_config_key: String,
    nango_connection_id: String,
}

#[derive(Debug)]
pub enum CheckoutError {
    Retryable(String),
    Terminal {
        message: String,
        reason_code: String,
    },
}

impl CheckoutError {
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::Retryable(_))
    }

    pub fn reason_code(&self) -> Option<&str> {
        match self {
            Self::Retryable(_) => None,
            Self::Terminal { reason_code, .. } => Some(reason_code),
        }
    }
}

impl fmt::Display for CheckoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retryable(message) | Self::Terminal { message, .. } => {
                write!(formatter, "{message}")
            }
        }
    }
}

pub async fn consume(
    env: &Env,
    config: &NangoConfig,
    job: &StripeCheckoutJob,
) -> Result<(), CheckoutError> {
    let request = match checkout_request(job) {
        Ok(request) => request,
        Err(error) if error.is_retryable() => return Err(error),
        Err(error) => {
            record_attention(env, job, error.reason_code().unwrap_or("checkout_contract")).await?;
            return Err(error);
        }
    };
    let binding = match resolve_stripe_binding(env, job).await {
        Ok(binding) => binding,
        Err(error @ CheckoutError::Retryable(_)) => return Err(error),
        Err(error @ CheckoutError::Terminal { .. }) => {
            record_attention(
                env,
                job,
                error.reason_code().unwrap_or("checkout_connection"),
            )
            .await?;
            return Err(error);
        }
    };
    let stripe = WorkerStripeClient::with_nango_base_url(
        config.secret_key.clone(),
        binding.provider_config_key,
        binding.nango_connection_id,
        &config.api_base_url,
    );
    match stripe.create_checkout(&request).await {
        Ok(session) => {
            let checkout_url = session
                .url
                .ok_or_else(|| terminal("Stripe Checkout URL is missing", "checkout_response"))?;
            if !is_checkout_session_url(&checkout_url) {
                let outcome = terminal(
                    "Stripe Checkout URL is not a valid HTTPS URL",
                    "checkout_response",
                );
                record_attention(
                    env,
                    job,
                    outcome.reason_code().unwrap_or("checkout_response"),
                )
                .await?;
                return Err(outcome);
            }
            record_prepared(env, job, session.id, checkout_url).await
        }
        Err(error) if error.is_retryable() => Err(retryable(format!(
            "Stripe Checkout request can be retried: {error}"
        ))),
        Err(error) => {
            let outcome = terminal(
                format!("Stripe Checkout needs merchant attention: {error}"),
                stripe_reason(&error),
            );
            record_attention(
                env,
                job,
                outcome.reason_code().unwrap_or("checkout_configuration"),
            )
            .await?;
            Err(outcome)
        }
    }
}

fn checkout_request(job: &StripeCheckoutJob) -> Result<ConnectedCheckoutRequest, CheckoutError> {
    if job.stripe_connection_id.is_nil()
        || !job.connected_account_id.starts_with("acct_")
        || job.currency.len() != 3
        || !job.currency.bytes().all(|byte| byte.is_ascii_lowercase())
        || job.line_items.is_empty()
        || !is_checkout_return_url(&job.success_url)
        || !is_checkout_return_url(&job.cancel_url)
    {
        return Err(terminal(
            "Checkout job configuration is not valid",
            "checkout_contract",
        ));
    }
    let interval = match (job.billing_mode, job.billing_interval) {
        (BillingMode::OneTime, None) => None,
        (BillingMode::Subscription, Some(BillingInterval::Month)) => Some("month".to_string()),
        (BillingMode::Subscription, Some(BillingInterval::Year)) => Some("year".to_string()),
        _ => {
            return Err(terminal(
                "Checkout billing cadence is not valid",
                "checkout_contract",
            ));
        }
    };
    let line_items = job
        .line_items
        .iter()
        .map(|item| {
            if !item.stripe_product_id.starts_with("prod_")
                || item.quantity == 0
                || item.unit_amount <= 0
            {
                return Err(terminal(
                    "Checkout line item is not valid",
                    "checkout_contract",
                ));
            }
            Ok(ConnectedCheckoutLineItem {
                product_id: item.stripe_product_id.clone(),
                currency: job.currency.clone(),
                unit_amount: item.unit_amount,
                quantity: item.quantity,
                recurring_interval: interval.clone(),
            })
        })
        .collect::<Result<Vec<_>, CheckoutError>>()?;
    Ok(ConnectedCheckoutRequest {
        mode: match job.billing_mode {
            BillingMode::OneTime => "payment",
            BillingMode::Subscription => "subscription",
        }
        .to_string(),
        line_items,
        success_url: job.success_url.clone(),
        cancel_url: job.cancel_url.clone(),
        metadata: vec![
            ("haggle_agreement_id".into(), job.agreement_id.clone()),
            (
                "haggle_agreement_version".into(),
                job.agreement_version.to_string(),
            ),
            ("haggle_terms_hash".into(), job.terms_hash.clone()),
            ("haggle_session_id".into(), job.session_id.clone()),
        ],
        idempotency_key: job.idempotency_key.clone(),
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

async fn resolve_stripe_binding(
    env: &Env,
    job: &StripeCheckoutJob,
) -> Result<CheckoutStripeBinding, CheckoutError> {
    let organisation_namespace = env
        .durable_object("ORGANISATION")
        .map_err(|error| retryable(format!("Organisation binding is unavailable: {error}")))?;
    let session_namespace = env
        .durable_object("HAGGLE_SESSION")
        .map_err(|error| retryable(format!("Session binding is unavailable: {error}")))?;
    let client = DurableObjectCQRSClient::create(organisation_namespace, session_namespace);
    let query = ApiQuery::StripeConnection(
        StripeConnectionQuery::ResolveStripeConnectionForIntegration {
            organisation_id: job.organisation_id.clone(),
            stripe_connection_id: job.stripe_connection_id,
        },
    );
    let mut response = client
        .send_query_with_body(
            DoNamespace::Org,
            &job.organisation_id,
            query,
            &User::internal("haggle-checkout"),
            "/api/query",
        )
        .await
        .map_err(|error| retryable(format!("Stripe connection could not be resolved: {error}")))?;
    let status = response.status_code();
    if status >= 500 {
        return Err(retryable(format!(
            "Stripe connection resolution returned {status}"
        )));
    }
    if !(200..300).contains(&status) {
        return Err(terminal(
            "The Stripe connection is unavailable",
            "checkout_connection",
        ));
    }
    let response_body = response.text().await.map_err(|error| {
        retryable(format!(
            "Stripe connection response could not be read: {error}"
        ))
    })?;
    let connection: Option<CheckoutStripeConnection> = serde_json::from_str(&response_body)
        .map_err(|error| {
            retryable(format!(
                "Stripe connection response could not be decoded: {error}"
            ))
        })?;
    let connection = connection.ok_or_else(|| {
        terminal(
            "The Stripe connection is unavailable",
            "checkout_connection",
        )
    })?;
    if connection.stripe_connection_id != job.stripe_connection_id
        || connection.state != StripeConnectionState::Active
        || connection.stripe_account_id.as_deref() != Some(job.connected_account_id.as_str())
    {
        return Err(terminal(
            "The Stripe connection no longer matches the accepted agreement",
            "checkout_connection",
        ));
    }
    let nango_connection_id = connection.nango_connection_id.ok_or_else(|| {
        terminal(
            "The Stripe authorization is unavailable",
            "checkout_authorization",
        )
    })?;
    let provider_config_key = connection.provider_config_key.ok_or_else(|| {
        terminal(
            "The Stripe authorization integration is unavailable",
            "checkout_authorization",
        )
    })?;
    Ok(CheckoutStripeBinding {
        provider_config_key,
        nango_connection_id,
    })
}

async fn record_prepared(
    env: &Env,
    job: &StripeCheckoutJob,
    stripe_checkout_session_id: String,
    checkout_url: String,
) -> Result<(), CheckoutError> {
    let command = ApiCommand::HaggleSession(HaggleSessionCommand::RecordCheckoutPrepared {
        organisation_id: job.organisation_id.clone(),
        session_id: job.session_id.clone(),
        command_id: format!("checkout-prepared:{stripe_checkout_session_id}"),
        agreement_version: job.agreement_version,
        attempt: job.attempt,
        connected_account_id: job.connected_account_id.clone(),
        stripe_checkout_session_id,
        checkout_url,
        idempotency_key: job.idempotency_key.clone(),
    });
    record(env, job, &command).await
}

async fn record_attention(
    env: &Env,
    job: &StripeCheckoutJob,
    reason_code: &str,
) -> Result<(), CheckoutError> {
    let command = ApiCommand::HaggleSession(HaggleSessionCommand::RecordCheckoutAttention {
        organisation_id: job.organisation_id.clone(),
        session_id: job.session_id.clone(),
        command_id: format!("checkout-attention:{}", job.idempotency_key),
        agreement_version: job.agreement_version,
        attempt: job.attempt,
        reason_code: reason_code.to_string(),
    });
    record(env, job, &command).await
}

async fn record(
    env: &Env,
    job: &StripeCheckoutJob,
    command: &ApiCommand,
) -> Result<(), CheckoutError> {
    let organisation_namespace = env
        .durable_object("ORGANISATION")
        .map_err(|error| retryable(format!("Organisation binding is unavailable: {error}")))?;
    let session_namespace = env
        .durable_object("HAGGLE_SESSION")
        .map_err(|error| retryable(format!("Session binding is unavailable: {error}")))?;
    let client = DurableObjectCQRSClient::create(organisation_namespace, session_namespace);
    let mut response = client
        .send_command(
            DoNamespace::Session,
            &job.session_id,
            command,
            &User::internal("haggle-checkout"),
            "/api/command",
        )
        .await
        .map_err(|error| retryable(format!("Checkout result could not be recorded: {error}")))?;
    let status = response.status_code();
    if (200..300).contains(&status) {
        return Ok(());
    }
    let detail = response.text().await.unwrap_or_default();
    Err(retryable(format!(
        "Checkout result returned {status}: {detail}"
    )))
}

fn stripe_reason(error: &StripeError) -> &'static str {
    match error {
        StripeError::ApiResponse {
            status: 401 | 403, ..
        } => "checkout_authorization",
        StripeError::MissingUrl | StripeError::InvalidResponse(_) => "checkout_response",
        _ => "checkout_configuration",
    }
}

fn retryable(message: impl Into<String>) -> CheckoutError {
    CheckoutError::Retryable(message.into())
}

fn terminal(message: impl Into<String>, reason_code: impl Into<String>) -> CheckoutError {
    CheckoutError::Terminal {
        message: message.into(),
        reason_code: reason_code.into(),
    }
}

#[cfg(test)]
mod tests {
    use lets_haggle_cloud_core::{BillingMode, StripeCheckoutJob, StripeCheckoutLineItem};

    use super::{checkout_request, is_checkout_session_url};

    fn job() -> StripeCheckoutJob {
        StripeCheckoutJob {
            organisation_id: "org_1".into(),
            session_id: "hgl_1".into(),
            agreement_id: "agr.hgl_1.2".into(),
            agreement_version: 2,
            terms_hash: "terms_hash".into(),
            stripe_connection_id: uuid::Uuid::now_v7(),
            connected_account_id: "acct_123".into(),
            billing_mode: BillingMode::OneTime,
            billing_interval: None,
            currency: "gbp".into(),
            line_items: vec![StripeCheckoutLineItem {
                item_id: "item_1".into(),
                stripe_product_id: "prod_123".into(),
                quantity: 1,
                unit_amount: 8_200,
            }],
            success_url: "https://merchant.example/success".into(),
            cancel_url: "https://merchant.example/cancel".into(),
            attempt: 1,
            idempotency_key: "checkout:acct_123:hgl_1:2:1".into(),
        }
    }

    #[test]
    fn builds_direct_checkout_from_the_frozen_job() {
        let request = checkout_request(&job()).expect("checkout request");
        assert_eq!(request.mode, "payment");
        assert_eq!(request.line_items[0].unit_amount, 8_200);
        assert_eq!(request.metadata[0].0, "haggle_agreement_id");
    }

    #[test]
    fn rejects_browser_incompatible_amounts_before_stripe() {
        let mut invalid = job();
        invalid.line_items[0].unit_amount = 0;
        assert!(checkout_request(&invalid).is_err());
    }

    #[test]
    fn accepts_long_opaque_checkout_session_urls() {
        let checkout_url = format!(
            "https://checkout.stripe.com/c/pay/cs_test_123#{}",
            "x".repeat(700)
        );
        assert!(is_checkout_session_url(&checkout_url));
        assert!(!is_checkout_session_url(
            "http://checkout.stripe.com/c/pay/cs_test_123"
        ));
    }
}
