use lets_haggle_workers_shared::{ConfigTrait, SetupError};
use worker::Env;

#[derive(Clone)]
pub struct NangoConfig {
    pub secret_key: String,
    pub api_base_url: String,
}

impl ConfigTrait<NangoConfig> for NangoConfig {
    fn from_env(env: &Env) -> Result<Self, SetupError> {
        Ok(Self {
            secret_key: secret_or_var(env, "NANGO_SECRET_KEY")?,
            api_base_url: service_base_url(env, "NANGO_API_BASE_URL", "https://api.nango.dev")?,
        })
    }
}

#[derive(Clone)]
pub struct NotificationConfig {
    pub clerk_secret_key: String,
    pub cloudflare_account_id: String,
    pub cloudflare_email_api_token: String,
    pub contact_encryption_secret: String,
    pub customer_url: String,
    pub email_from: String,
    pub owner_url: String,
    pub clerk_api_base_url: String,
    pub email_api_base_url: String,
}

impl ConfigTrait<NotificationConfig> for NotificationConfig {
    fn from_env(env: &Env) -> Result<Self, SetupError> {
        Ok(Self {
            clerk_secret_key: secret_or_var(env, "CLERK_SECRET_KEY")?,
            cloudflare_account_id: Self::parse(env, "CLOUDFLARE_ACCOUNT_ID")?,
            cloudflare_email_api_token: secret_or_var(env, "CLOUDFLARE_EMAIL_API_TOKEN")?,
            contact_encryption_secret: secret_or_var(env, "HAGGLE_CONTACT_ENCRYPTION_SECRET")?,
            customer_url: Self::parse(env, "HAGGLE_CUSTOMER_URL")?,
            email_from: Self::parse(env, "HAGGLE_EMAIL_FROM")?,
            owner_url: Self::parse(env, "HAGGLE_OWNER_URL")?,
            clerk_api_base_url: service_base_url(
                env,
                "CLERK_API_BASE_URL",
                "https://api.clerk.com",
            )?,
            email_api_base_url: service_base_url(
                env,
                "CLOUDFLARE_EMAIL_API_BASE_URL",
                "https://api.cloudflare.com/client/v4/accounts",
            )?,
        })
    }
}

fn secret_or_var(env: &Env, name: &str) -> Result<String, SetupError> {
    env.secret(name)
        .map(|value| value.to_string())
        .or_else(|_| env.var(name).map(|value| value.to_string()))
        .map_err(|error| SetupError::MissingVariable(format!("{name}: {error}")))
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
