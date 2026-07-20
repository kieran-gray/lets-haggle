use lets_haggle_cloud_core::StripeEnvironment;
use lets_haggle_workers_shared::{ConfigTrait, SetupError};
use serde::Deserialize;
use worker::Env;

#[derive(Clone)]
pub struct Config {
    pub allowed_origins: Vec<String>,
    pub haggle_gateway_secret: String,
    pub merchant_agreement_keys: Vec<MerchantAgreementKey>,
    pub nango: NangoConfig,
}

#[derive(Clone)]
pub struct NangoConfig {
    pub secret_key: String,
    pub webhook_secret: String,
    pub api_base_url: String,
    pub live_integration_id: String,
    pub sandbox_app_domain: Option<String>,
    pub live_app_domain: Option<String>,
    pub stripe_webhook_url: Option<String>,
}

impl NangoConfig {
    pub fn integration_id(&self, environment: StripeEnvironment) -> &str {
        match environment {
            StripeEnvironment::Sandbox => "stripe-app-sandbox",
            StripeEnvironment::Live => &self.live_integration_id,
        }
    }

    pub fn app_domain(&self, environment: StripeEnvironment) -> Option<&str> {
        match environment {
            StripeEnvironment::Sandbox => self.sandbox_app_domain.as_deref(),
            StripeEnvironment::Live => self.live_app_domain.as_deref(),
        }
    }
}

#[derive(Clone, Deserialize)]
pub struct MerchantAgreementKey {
    pub key: String,
    pub organisation_id: String,
}

impl ConfigTrait<Config> for Config {
    fn from_env(env: &Env) -> Result<Self, SetupError> {
        let allowed_origins = Self::parse_csv(env, "ALLOWED_ORIGINS")?;
        let haggle_gateway_secret = secret_or_var_with_minimum(env, "HAGGLE_GATEWAY_SECRET", 32)?;
        let merchant_agreement_keys_value =
            optional_secret_or_var(env, "HAGGLE_MERCHANT_AGREEMENT_KEYS");
        let merchant_agreement_keys =
            parse_merchant_agreement_keys(merchant_agreement_keys_value.as_deref())?;
        let nango = NangoConfig {
            secret_key: secret_or_var(env, "NANGO_SECRET_KEY")?,
            webhook_secret: secret_or_var(env, "NANGO_WEBHOOK_SECRET")?,
            api_base_url: service_base_url(env, "NANGO_API_BASE_URL", "https://api.nango.dev")?,
            live_integration_id: required_identifier(env, "NANGO_STRIPE_LIVE_INTEGRATION_ID")?,
            sandbox_app_domain: optional_identifier(env, "NANGO_STRIPE_SANDBOX_APP_DOMAIN")?,
            live_app_domain: optional_identifier(env, "NANGO_STRIPE_LIVE_APP_DOMAIN")?,
            stripe_webhook_url: optional_https_url(env, "NANGO_STRIPE_WEBHOOK_URL")?,
        };
        Ok(Self {
            allowed_origins,
            haggle_gateway_secret,
            merchant_agreement_keys,
            nango,
        })
    }
}

fn secret_or_var(env: &Env, name: &str) -> Result<String, SetupError> {
    secret_or_var_with_minimum(env, name, 1)
}

fn secret_or_var_with_minimum(
    env: &Env,
    name: &str,
    minimum_bytes: usize,
) -> Result<String, SetupError> {
    let value = env
        .secret(name)
        .map(|value| value.to_string())
        .or_else(|_| env.var(name).map(|value| value.to_string()))
        .map_err(|error| SetupError::MissingVariable(format!("{name}: {error}")))?;
    validate_secret(name, value, minimum_bytes)
}

fn validate_secret(name: &str, value: String, minimum_bytes: usize) -> Result<String, SetupError> {
    if value.trim().is_empty() || value.len() < minimum_bytes {
        return Err(SetupError::InvalidVariable(format!(
            "{name} must contain at least {minimum_bytes} bytes"
        )));
    }
    Ok(value)
}

fn optional_secret_or_var(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .map(|value| value.to_string())
        .or_else(|_| env.var(name).map(|value| value.to_string()))
        .ok()
}

fn parse_merchant_agreement_keys(
    value: Option<&str>,
) -> Result<Vec<MerchantAgreementKey>, SetupError> {
    let Some(value) = value.filter(|value| !value.trim().is_empty()) else {
        return Ok(Vec::new());
    };
    let keys = serde_json::from_str::<Vec<MerchantAgreementKey>>(value).map_err(|error| {
        SetupError::InvalidVariable(format!(
            "HAGGLE_MERCHANT_AGREEMENT_KEYS is not valid JSON: {error}"
        ))
    })?;
    if keys.iter().any(|entry| {
        entry.key.len() < 24 || entry.key.len() > 256 || entry.organisation_id.is_empty()
    }) {
        return Err(SetupError::InvalidVariable(
            "HAGGLE_MERCHANT_AGREEMENT_KEYS entries must contain scoped keys".to_string(),
        ));
    }
    Ok(keys)
}

fn required_identifier(env: &Env, name: &str) -> Result<String, SetupError> {
    let value = env
        .var(name)
        .map_err(|error| SetupError::MissingVariable(format!("{name}: {error}")))?
        .to_string();
    validate_identifier(name, value)
}

fn optional_identifier(env: &Env, name: &str) -> Result<Option<String>, SetupError> {
    let Ok(value) = env.var(name) else {
        return Ok(None);
    };
    let value = value.to_string();
    if value.trim().is_empty() {
        return Ok(None);
    }
    validate_identifier(name, value).map(Some)
}

fn validate_identifier(name: &str, value: String) -> Result<String, SetupError> {
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(SetupError::InvalidVariable(format!(
            "{name} must be an integration or channel identifier"
        )));
    }
    Ok(value)
}

fn optional_https_url(env: &Env, name: &str) -> Result<Option<String>, SetupError> {
    let Ok(value) = env.var(name) else {
        return Ok(None);
    };
    let value = value.to_string();
    if value.trim().is_empty() {
        return Ok(None);
    }
    if value.len() > 2048 || !value.starts_with("https://") {
        return Err(SetupError::InvalidVariable(format!(
            "{name} must be a public HTTPS URL"
        )));
    }
    Ok(Some(value))
}

fn service_base_url(env: &Env, name: &str, default: &str) -> Result<String, SetupError> {
    let value = env
        .var(name)
        .map(|value| value.to_string())
        .unwrap_or_else(|_| default.to_string());
    let local = value.starts_with("http://127.0.0.1:") || value.starts_with("http://localhost:");
    if value.len() > 500
        || value.bytes().any(|byte| byte.is_ascii_whitespace())
        || (!value.starts_with("https://") && !local)
    {
        return Err(SetupError::InvalidVariable(format!(
            "{name} must use HTTPS or an explicit loopback URL"
        )));
    }
    Ok(value.trim_end_matches('/').to_string())
}

#[cfg(test)]
mod tests {
    use super::{parse_merchant_agreement_keys, validate_secret};

    #[test]
    fn required_secrets_reject_empty_and_short_values() {
        assert!(validate_secret("SECRET", String::new(), 1).is_err());
        assert!(validate_secret("SECRET", "   ".to_string(), 1).is_err());
        assert!(validate_secret("SECRET", "too-short".to_string(), 32).is_err());
        assert_eq!(
            validate_secret("SECRET", "x".repeat(32), 32).unwrap(),
            "x".repeat(32)
        );
    }

    #[test]
    fn merchant_agreement_keys_are_optional() {
        assert!(parse_merchant_agreement_keys(None).unwrap().is_empty());
        assert!(
            parse_merchant_agreement_keys(Some("   "))
                .unwrap()
                .is_empty()
        );
        assert!(
            parse_merchant_agreement_keys(Some("[]"))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn configured_merchant_agreement_keys_remain_scoped() {
        let keys = parse_merchant_agreement_keys(Some(
            r#"[{"key":"merchant-agreement-key-1234","organisation_id":"org_test"}]"#,
        ))
        .unwrap();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].key, "merchant-agreement-key-1234");
        assert_eq!(keys[0].organisation_id, "org_test");
        assert!(parse_merchant_agreement_keys(Some("{}")).is_err());
        assert!(
            parse_merchant_agreement_keys(Some(
                r#"[{"key":"too-short","organisation_id":"org_test"}]"#
            ))
            .is_err()
        );
    }
}
