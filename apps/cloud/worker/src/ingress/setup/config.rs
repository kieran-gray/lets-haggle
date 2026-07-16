use lets_haggle_workers_shared::{ConfigTrait, SetupError};
use serde::Deserialize;
use worker::Env;

#[derive(Clone)]
pub struct Config {
    pub allowed_origins: Vec<String>,
    pub haggle_gateway_secret: String,
    pub merchant_agreement_keys: Vec<MerchantAgreementKey>,
}

#[derive(Clone, Deserialize)]
pub struct MerchantAgreementKey {
    pub key: String,
    pub organisation_id: String,
}

impl ConfigTrait<Config> for Config {
    fn from_env(env: &Env) -> Result<Self, SetupError> {
        let allowed_origins = Self::parse_csv(env, "ALLOWED_ORIGINS")?;
        let haggle_gateway_secret = secret_or_var(env, "HAGGLE_GATEWAY_SECRET")?;
        let merchant_agreement_keys = serde_json::from_str::<Vec<MerchantAgreementKey>>(
            &secret_or_var(env, "HAGGLE_MERCHANT_AGREEMENT_KEYS")?,
        )
        .map_err(|error| {
            SetupError::InvalidVariable(format!(
                "HAGGLE_MERCHANT_AGREEMENT_KEYS is not valid JSON: {error}"
            ))
        })?;
        if merchant_agreement_keys.is_empty()
            || merchant_agreement_keys.iter().any(|entry| {
                entry.key.len() < 24 || entry.key.len() > 256 || entry.organisation_id.is_empty()
            })
        {
            return Err(SetupError::InvalidVariable(
                "HAGGLE_MERCHANT_AGREEMENT_KEYS must contain scoped keys".to_string(),
            ));
        }
        Ok(Self {
            allowed_origins,
            haggle_gateway_secret,
            merchant_agreement_keys,
        })
    }
}

fn secret_or_var(env: &Env, name: &str) -> Result<String, SetupError> {
    env.secret(name)
        .map(|value| value.to_string())
        .or_else(|_| env.var(name).map(|value| value.to_string()))
        .map_err(|error| SetupError::MissingVariable(format!("{name}: {error}")))
}
