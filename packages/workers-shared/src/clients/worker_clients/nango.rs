use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{collections::BTreeMap, error::Error, fmt};
use worker::{Fetch, Headers, Method, Request, RequestInit};

const NANGO_CONNECT_SESSIONS_URL: &str = "https://api.nango.dev/connect/sessions";
const NANGO_RECONNECT_SESSIONS_URL: &str = "https://api.nango.dev/connect/sessions/reconnect";
const NANGO_PROXY_BASE_URL: &str = "https://api.nango.dev/proxy";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NangoConnectSessionRequest {
    pub tags: BTreeMap<String, String>,
    pub allowed_integrations: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub integrations_config_defaults: BTreeMap<String, NangoIntegrationConfigDefaults>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NangoIntegrationConfigDefaults {
    pub connection_config: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NangoReconnectSessionRequest {
    pub connection_id: String,
    pub integration_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct NangoSession {
    pub token: String,
}

#[derive(Debug, Deserialize)]
struct NangoSessionEnvelope {
    data: NangoSession,
}

#[derive(Debug)]
pub enum NangoError {
    RequestFailed(String),
    ApiResponse { status: u16 },
    InvalidResponse(String),
}

impl fmt::Display for NangoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RequestFailed(message) => write!(formatter, "Nango request failed: {message}"),
            Self::ApiResponse { status } => write!(formatter, "Nango returned status {status}"),
            Self::InvalidResponse(message) => {
                write!(formatter, "Invalid Nango response: {message}")
            }
        }
    }
}

impl Error for NangoError {}

impl NangoError {
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::RequestFailed(_) | Self::InvalidResponse(_) => true,
            Self::ApiResponse { status } => *status == 429 || *status >= 500,
        }
    }
}

pub struct WorkerNangoClient {
    secret_key: String,
    api_base_url: String,
}

impl WorkerNangoClient {
    pub fn new(secret_key: String) -> Self {
        Self::with_base_url(secret_key, "https://api.nango.dev")
    }

    pub fn with_base_url(secret_key: String, api_base_url: &str) -> Self {
        Self {
            secret_key,
            api_base_url: api_base_url.trim_end_matches('/').to_string(),
        }
    }

    pub async fn create_connect_session(
        &self,
        request: &NangoConnectSessionRequest,
    ) -> Result<NangoSession, NangoError> {
        self.post_session(
            &self.endpoint(NANGO_CONNECT_SESSIONS_URL, "/connect/sessions"),
            request,
        )
        .await
    }

    pub async fn create_reconnect_session(
        &self,
        request: &NangoReconnectSessionRequest,
    ) -> Result<NangoSession, NangoError> {
        self.post_session(
            &self.endpoint(NANGO_RECONNECT_SESSIONS_URL, "/connect/sessions/reconnect"),
            request,
        )
        .await
    }

    pub async fn proxy_get<T: DeserializeOwned>(
        &self,
        provider_config_key: &str,
        connection_id: &str,
        path: &str,
    ) -> Result<T, NangoError> {
        let headers = self.auth_headers()?;
        headers
            .set("Provider-Config-Key", provider_config_key)
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        headers
            .set("Connection-Id", connection_id)
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        let mut init = RequestInit::new();
        init.with_method(Method::Get).with_headers(headers);
        let request = Request::new_with_init(
            &format!(
                "{}/{}",
                self.endpoint(NANGO_PROXY_BASE_URL, "/proxy"),
                path.trim_start_matches('/')
            ),
            &init,
        )
        .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        Self::send_json(request).await
    }

    pub async fn proxy_post_form<T: DeserializeOwned>(
        &self,
        provider_config_key: &str,
        connection_id: &str,
        path: &str,
        params: &[(String, String)],
        idempotency_key: &str,
    ) -> Result<T, NangoError> {
        let headers = self.auth_headers()?;
        headers
            .set("Provider-Config-Key", provider_config_key)
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        headers
            .set("Connection-Id", connection_id)
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        headers
            .set("Content-Type", "application/x-www-form-urlencoded")
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        headers
            .set(
                &forwarded_header("Content-Type"),
                "application/x-www-form-urlencoded",
            )
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        headers
            .set(&forwarded_header("Idempotency-Key"), idempotency_key)
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(form_body(params).into()));
        let request = Request::new_with_init(
            &format!(
                "{}/{}",
                self.endpoint(NANGO_PROXY_BASE_URL, "/proxy"),
                path.trim_start_matches('/')
            ),
            &init,
        )
        .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        Self::send_json(request).await
    }

    async fn post_session<T: Serialize>(
        &self,
        endpoint: &str,
        body: &T,
    ) -> Result<NangoSession, NangoError> {
        let headers = self.auth_headers()?;
        headers
            .set("Content-Type", "application/json")
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        let body = serde_json::to_string(body)
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(body.into()));
        let request = Request::new_with_init(endpoint, &init)
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        let envelope: NangoSessionEnvelope = Self::send_json(request).await?;
        if envelope.data.token.trim().is_empty() {
            return Err(NangoError::InvalidResponse(
                "connect session token is missing".to_string(),
            ));
        }
        Ok(envelope.data)
    }

    fn auth_headers(&self) -> Result<Headers, NangoError> {
        let headers = Headers::new();
        headers
            .set("Authorization", &format!("Bearer {}", self.secret_key))
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        Ok(headers)
    }

    fn endpoint(&self, production: &str, path: &str) -> String {
        if self.api_base_url == "https://api.nango.dev" {
            production.to_string()
        } else {
            format!("{}{}", self.api_base_url, path)
        }
    }

    async fn send_json<T: DeserializeOwned>(request: Request) -> Result<T, NangoError> {
        let mut response = Fetch::Request(request)
            .send()
            .await
            .map_err(|error| NangoError::RequestFailed(error.to_string()))?;
        let status = response.status_code();
        if !(200..300).contains(&status) {
            return Err(NangoError::ApiResponse { status });
        }
        response
            .json()
            .await
            .map_err(|error| NangoError::InvalidResponse(error.to_string()))
    }
}

fn form_body(params: &[(String, String)]) -> String {
    params
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn forwarded_header(header: &str) -> String {
    format!("nango-proxy-{}", header.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connect_session_keeps_internal_identity_in_tags() {
        let request = NangoConnectSessionRequest {
            tags: BTreeMap::from([
                ("organization_id".into(), "org_123".into()),
                ("stripe_connection_id".into(), "internal-id".into()),
            ]),
            allowed_integrations: vec!["stripe-app-sandbox".into()],
            integrations_config_defaults: BTreeMap::new(),
        };
        let value = serde_json::to_value(request).unwrap();

        assert_eq!(
            value.pointer("/tags/stripe_connection_id"),
            Some(&serde_json::json!("internal-id"))
        );
        assert!(value.get("connection_id").is_none());
        assert!(value.get("integrations_config_defaults").is_none());
    }

    #[test]
    fn connect_session_can_supply_headless_connection_configuration() {
        let request = NangoConnectSessionRequest {
            tags: BTreeMap::new(),
            allowed_integrations: vec!["stripe-app-sandbox-external-live".into()],
            integrations_config_defaults: BTreeMap::from([(
                "stripe-app-sandbox-external-live".into(),
                NangoIntegrationConfigDefaults {
                    connection_config: BTreeMap::from([
                        ("appDomain".into(), "chnlink_example".into()),
                        (
                            "webhook_url".into(),
                            "https://app.example.com/api/v1/stripe/nango/webhook".into(),
                        ),
                    ]),
                },
            )]),
        };
        let value = serde_json::to_value(request).unwrap();

        assert_eq!(
            value.pointer(
                "/integrations_config_defaults/stripe-app-sandbox-external-live/connection_config/appDomain"
            ),
            Some(&serde_json::json!("chnlink_example"))
        );
        assert_eq!(
            value.pointer(
                "/integrations_config_defaults/stripe-app-sandbox-external-live/connection_config/webhook_url"
            ),
            Some(&serde_json::json!(
                "https://app.example.com/api/v1/stripe/nango/webhook"
            ))
        );
    }

    #[test]
    fn reconnect_session_uses_the_nango_connection_id() {
        let value = serde_json::to_value(NangoReconnectSessionRequest {
            connection_id: "nango-id".into(),
            integration_id: "stripe-app".into(),
        })
        .unwrap();

        assert_eq!(
            value.get("connection_id"),
            Some(&serde_json::json!("nango-id"))
        );
    }

    #[test]
    fn proxy_form_encoding_preserves_nested_stripe_parameters() {
        assert_eq!(
            form_body(&[
                (
                    "line_items[0][price_data][product]".into(),
                    "prod_123".into()
                ),
                ("metadata[haggle_agreement_id]".into(), "agr.1".into()),
            ]),
            "line_items%5B0%5D%5Bprice_data%5D%5Bproduct%5D=prod_123&metadata%5Bhaggle_agreement_id%5D=agr.1"
        );
    }

    #[test]
    fn proxy_prefixes_the_stripe_idempotency_header() {
        assert_eq!(
            forwarded_header("Idempotency-Key"),
            "nango-proxy-idempotency-key"
        );
    }

    #[test]
    fn proxy_prefixes_the_stripe_content_type_header() {
        assert_eq!(forwarded_header("Content-Type"), "nango-proxy-content-type");
    }
}
