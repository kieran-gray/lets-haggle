use lets_haggle_workers_shared::{ConfigTrait, SetupError};
use worker::Env;

#[derive(Clone)]
pub struct CheckoutConfig {
    pub stripe_secret_key: String,
}

impl ConfigTrait<CheckoutConfig> for CheckoutConfig {
    fn from_env(env: &Env) -> Result<Self, SetupError> {
        Ok(Self {
            stripe_secret_key: secret_or_var(env, "STRIPE_SECRET_KEY")?,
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
        })
    }
}

fn secret_or_var(env: &Env, name: &str) -> Result<String, SetupError> {
    env.secret(name)
        .map(|value| value.to_string())
        .or_else(|_| env.var(name).map(|value| value.to_string()))
        .map_err(|error| SetupError::MissingVariable(format!("{name}: {error}")))
}
