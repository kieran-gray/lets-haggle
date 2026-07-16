use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use serde::{Deserialize, de::DeserializeOwned};
use std::{error::Error, fmt};
use tracing::error;
use worker::{Fetch, Headers, Method, Request, RequestInit};

#[derive(Debug, Clone, Deserialize)]
pub struct CheckoutSessionResponse {
    pub id: String,
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectedCheckoutLineItem {
    pub product_id: String,
    pub currency: String,
    pub unit_amount: i64,
    pub quantity: u32,
    pub recurring_interval: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectedCheckoutRequest {
    pub connected_account_id: String,
    pub mode: String,
    pub line_items: Vec<ConnectedCheckoutLineItem>,
    pub success_url: String,
    pub cancel_url: String,
    pub metadata: Vec<(String, String)>,
    pub idempotency_key: String,
}

#[derive(Debug)]
pub enum StripeError {
    RequestFailed(String),
    ApiResponse { status: u16, message: String },
    InvalidResponse(String),
    MissingUrl,
}

impl fmt::Display for StripeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RequestFailed(message) => write!(formatter, "Stripe request failed: {message}"),
            Self::ApiResponse { status, message } => {
                write!(formatter, "Stripe returned status {status}: {message}")
            }
            Self::InvalidResponse(message) => {
                write!(formatter, "Invalid Stripe response: {message}")
            }
            Self::MissingUrl => write!(formatter, "Checkout Session URL is missing"),
        }
    }
}

impl Error for StripeError {}

impl StripeError {
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::RequestFailed(_) | Self::InvalidResponse(_) => true,
            Self::ApiResponse { status, .. } => *status == 429 || *status >= 500,
            Self::MissingUrl => false,
        }
    }
}

pub struct WorkerStripeClient {
    api_key: String,
}

impl WorkerStripeClient {
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }

    fn create_auth_headers(&self) -> Result<Headers, StripeError> {
        let headers = Headers::new();
        headers
            .set(
                "Authorization",
                &format!("Basic {}", BASE64.encode(format!("{}:", self.api_key))),
            )
            .map_err(|error| StripeError::RequestFailed(error.to_string()))?;
        headers
            .set("Content-Type", "application/x-www-form-urlencoded")
            .map_err(|error| StripeError::RequestFailed(error.to_string()))?;
        Ok(headers)
    }

    pub async fn create_connected_checkout(
        &self,
        request: &ConnectedCheckoutRequest,
    ) -> Result<CheckoutSessionResponse, StripeError> {
        let headers = self.create_auth_headers()?;
        headers
            .set("Stripe-Account", &request.connected_account_id)
            .map_err(|error| StripeError::RequestFailed(error.to_string()))?;
        headers
            .set("Idempotency-Key", &request.idempotency_key)
            .map_err(|error| StripeError::RequestFailed(error.to_string()))?;
        let session: CheckoutSessionResponse = self
            .post_form(
                "https://api.stripe.com/v1/checkout/sessions",
                headers,
                &Self::connected_checkout_params(request),
            )
            .await?;
        if session.url.is_none() {
            return Err(StripeError::MissingUrl);
        }
        Ok(session)
    }

    fn connected_checkout_params(request: &ConnectedCheckoutRequest) -> Vec<(String, String)> {
        let mut params = vec![
            ("mode".to_string(), request.mode.clone()),
            ("success_url".to_string(), request.success_url.clone()),
            ("cancel_url".to_string(), request.cancel_url.clone()),
        ];
        for (index, item) in request.line_items.iter().enumerate() {
            let prefix = format!("line_items[{index}]");
            params.extend([
                (
                    format!("{prefix}[price_data][product]"),
                    item.product_id.clone(),
                ),
                (
                    format!("{prefix}[price_data][currency]"),
                    item.currency.clone(),
                ),
                (
                    format!("{prefix}[price_data][unit_amount]"),
                    item.unit_amount.to_string(),
                ),
                (format!("{prefix}[quantity]"), item.quantity.to_string()),
            ]);
            if let Some(interval) = &item.recurring_interval {
                params.push((
                    format!("{prefix}[price_data][recurring][interval]"),
                    interval.clone(),
                ));
            }
        }
        for (key, value) in &request.metadata {
            params.push((format!("metadata[{key}]"), value.clone()));
        }
        params
    }

    async fn post_form<T: DeserializeOwned>(
        &self,
        url: &str,
        headers: Headers,
        params: &[(String, String)],
    ) -> Result<T, StripeError> {
        let body = params
            .iter()
            .map(|(key, value)| {
                format!(
                    "{}={}",
                    urlencoding::encode(key),
                    urlencoding::encode(value)
                )
            })
            .collect::<Vec<_>>()
            .join("&");
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(body.into()));
        let request = Request::new_with_init(url, &init)
            .map_err(|error| StripeError::RequestFailed(error.to_string()))?;
        let mut response = Fetch::Request(request).send().await.map_err(|error| {
            StripeError::RequestFailed(format!("HTTP request could not complete: {error}"))
        })?;
        let status = response.status_code();
        if !(200..300).contains(&status) {
            let message = response.text().await.unwrap_or_default();
            error!(status, %message, "Stripe API response needs attention");
            return Err(StripeError::ApiResponse { status, message });
        }
        response
            .json()
            .await
            .map_err(|error| StripeError::InvalidResponse(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkout_uses_inline_price_data_and_opaque_agreement_metadata() {
        let params = WorkerStripeClient::connected_checkout_params(&ConnectedCheckoutRequest {
            connected_account_id: "acct_123".into(),
            mode: "payment".into(),
            line_items: vec![ConnectedCheckoutLineItem {
                product_id: "prod_123".into(),
                currency: "gbp".into(),
                unit_amount: 12_500,
                quantity: 2,
                recurring_interval: None,
            }],
            success_url: "https://shop.example/success".into(),
            cancel_url: "https://shop.example/cancel".into(),
            metadata: vec![("haggle_agreement_id".into(), "agr_123".into())],
            idempotency_key: "checkout:agr_123".into(),
        });
        assert!(params.contains(&(
            "line_items[0][price_data][product]".into(),
            "prod_123".into(),
        )));
        assert!(params.contains(&("metadata[haggle_agreement_id]".into(), "agr_123".into(),)));
    }
}
