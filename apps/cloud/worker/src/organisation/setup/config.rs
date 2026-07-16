use lets_haggle_workers_shared::{ConfigTrait, SetupError};
use worker::Env;

#[derive(Clone)]
pub struct Config {
    pub default_batch_size: i64,
}

impl ConfigTrait<Config> for Config {
    fn from_env(env: &Env) -> Result<Self, SetupError> {
        Ok(Self {
            default_batch_size: Self::parse(env, "DEFAULT_BATCH_SIZE")?,
        })
    }
}
