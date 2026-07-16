use anyhow::{Context, Result};
use lets_haggle_workers_shared::{
    ConfigTrait,
    clients::{AuthServiceClient, DurableObjectCQRSClient, FetcherAuthServiceClient},
};
use worker::Env;

use crate::ingress::Config;

pub struct AppState {
    pub config: Config,
    pub auth_service: Box<dyn AuthServiceClient>,
    pub do_client: DurableObjectCQRSClient,
}

impl AppState {
    fn create_do_client(env: &Env) -> Result<DurableObjectCQRSClient> {
        let org_namespace = env
            .durable_object("ORGANISATION")
            .context("Missing binding ORGANISATION")?;

        let session_namespace = env
            .durable_object("HAGGLE_SESSION")
            .context("Missing binding HAGGLE_SESSION")?;

        Ok(DurableObjectCQRSClient::create(
            org_namespace,
            session_namespace,
        ))
    }

    fn create_auth_service(env: &Env) -> Result<Box<dyn AuthServiceClient>> {
        let auth_service_fetcher = env
            .service("AUTH_SERVICE_API")
            .context("Missing binding AUTH_SERVICE_API")?;

        Ok(Box::new(FetcherAuthServiceClient::create(
            auth_service_fetcher,
        )))
    }

    pub fn from_env(env: &Env) -> Result<Self> {
        let config = Config::from_env(env)?;
        let auth_service = Self::create_auth_service(env)?;

        let do_client = Self::create_do_client(env)?;

        Ok(Self {
            config,
            auth_service,
            do_client,
        })
    }
}
