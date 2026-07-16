use std::fmt;

use lets_haggle_cloud_core::{
    ApiCommand, BillingInterval, BillingMode, HaggleSessionCommand, StripeCheckoutJob,
};
use lets_haggle_workers_shared::{
    User,
    clients::{
        ConnectedCheckoutLineItem, ConnectedCheckoutRequest, DoNamespace, DurableObjectCQRSClient,
        StripeError, WorkerStripeClient,
    },
};
use worker::Env;

use super::config::CheckoutConfig;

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
    config: &CheckoutConfig,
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
    let stripe = WorkerStripeClient::new(config.stripe_secret_key.clone());
    match stripe.create_connected_checkout(&request).await {
        Ok(session) => {
            let checkout_url = session
                .url
                .ok_or_else(|| terminal("Stripe Checkout URL is missing", "checkout_response"))?;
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
    if !job.connected_account_id.starts_with("acct_")
        || job.currency.len() != 3
        || !job.currency.bytes().all(|byte| byte.is_ascii_lowercase())
        || job.line_items.is_empty()
        || !job.success_url.starts_with("https://")
        || !job.cancel_url.starts_with("https://")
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
        connected_account_id: job.connected_account_id.clone(),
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

    use super::checkout_request;

    fn job() -> StripeCheckoutJob {
        StripeCheckoutJob {
            organisation_id: "org_1".into(),
            session_id: "hgl_1".into(),
            agreement_id: "agr.hgl_1.2".into(),
            agreement_version: 2,
            terms_hash: "terms_hash".into(),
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
        assert_eq!(request.connected_account_id, "acct_123");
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
}
