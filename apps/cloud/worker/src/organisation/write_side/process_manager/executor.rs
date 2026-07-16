use anyhow::{Result, anyhow};
use async_trait::async_trait;
use lets_haggle_cloud_core::SessionInitialization;
use lets_haggle_workers_shared::User;
use worker::{Headers, Method, ObjectNamespace, Request, RequestInit};

use crate::organisation::write_side::process_manager::Effect;

const DURABLE_OBJECT_BASE_URL: &str = "https://durable.lets-haggle.invalid";

#[async_trait(?Send)]
pub trait EffectExecutor {
    async fn execute(&self, effect: &Effect) -> Result<()>;
}

pub struct SessionEffectExecutor {
    session_namespace: ObjectNamespace,
}

impl SessionEffectExecutor {
    pub fn new(session_namespace: ObjectNamespace) -> Self {
        Self { session_namespace }
    }

    async fn initialize(&self, initialization: &SessionInitialization) -> Result<()> {
        let user = User::internal("session-process-manager");
        let headers = Headers::new();
        headers
            .set("X-User-Info", &serde_json::to_string(&user)?)
            .map_err(|error| anyhow!("Could not set session user header: {error}"))?;
        headers
            .set("Content-Type", "application/json")
            .map_err(|error| anyhow!("Could not set session content header: {error}"))?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(serde_json::to_string(initialization)?.into()));
        let request =
            Request::new_with_init(&format!("{DURABLE_OBJECT_BASE_URL}/api/initialize"), &init)
                .map_err(|error| {
                    anyhow!("Could not build session initialization request: {error}")
                })?;
        let stub = self
            .session_namespace
            .get_by_name(&initialization.session_id)
            .map_err(|error| anyhow!("Could not get session stub: {error}"))?;
        let mut response = stub
            .fetch_with_request(request)
            .await
            .map_err(|error| anyhow!("Session initialization could not complete: {error}"))?;
        let status = response.status_code();
        if !(200..300).contains(&status) {
            let detail = response.text().await.unwrap_or_default();
            return Err(anyhow!(
                "Session initialization returned {status}: {detail}"
            ));
        }
        Ok(())
    }
}

#[async_trait(?Send)]
impl EffectExecutor for SessionEffectExecutor {
    async fn execute(&self, effect: &Effect) -> Result<()> {
        match effect {
            Effect::InitializeHaggleSession { initialization, .. } => {
                self.initialize(initialization).await
            }
        }
    }
}
