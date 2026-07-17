use serde::Deserialize;
use std::{error::Error, fmt};

use super::nango::{NangoError, WorkerNangoClient};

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
    nango: WorkerNangoClient,
    provider_config_key: String,
    nango_connection_id: String,
}

impl WorkerStripeClient {
    pub fn new(
        nango_secret_key: String,
        provider_config_key: String,
        nango_connection_id: String,
    ) -> Self {
        Self::with_nango_base_url(
            nango_secret_key,
            provider_config_key,
            nango_connection_id,
            "https://api.nango.dev".to_string(),
        )
    }

    pub fn with_nango_base_url(
        nango_secret_key: String,
        provider_config_key: String,
        nango_connection_id: String,
        nango_api_base_url: String,
    ) -> Self {
        Self {
            nango: WorkerNangoClient::with_base_url(nango_secret_key, nango_api_base_url),
            provider_config_key,
            nango_connection_id,
        }
    }

    pub async fn create_checkout(
        &self,
        request: &ConnectedCheckoutRequest,
    ) -> Result<CheckoutSessionResponse, StripeError> {
        let session: CheckoutSessionResponse = self
            .nango
            .proxy_post_form(
                &self.provider_config_key,
                &self.nango_connection_id,
                "/v1/checkout/sessions",
                &Self::connected_checkout_params(request),
                &request.idempotency_key,
            )
            .await
            .map_err(map_nango_error)?;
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
}

fn map_nango_error(error: NangoError) -> StripeError {
    match error {
        NangoError::RequestFailed(message) => StripeError::RequestFailed(message),
        NangoError::ApiResponse { status } => StripeError::ApiResponse {
            status,
            message: "Nango-proxied Stripe request was rejected".into(),
        },
        NangoError::InvalidResponse(message) => StripeError::InvalidResponse(message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkout_uses_inline_price_data_and_opaque_agreement_metadata() {
        let params = WorkerStripeClient::connected_checkout_params(&ConnectedCheckoutRequest {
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
