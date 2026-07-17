use anyhow::{Result, anyhow};
use async_trait::async_trait;
use lets_haggle_workers_shared::User;
use worker::{Headers, Method, ObjectNamespace, Queue, Request, RequestInit};

use super::Effect;

const DURABLE_OBJECT_BASE_URL: &str = "https://durable.lets-haggle.invalid";

#[async_trait(?Send)]
pub trait EffectExecutor {
    async fn execute(&self, effect: &Effect) -> Result<()>;
}

pub struct SessionEffectExecutor {
    organisation_namespace: ObjectNamespace,
    notification_queue: Queue,
    commerce_queue: Queue,
}

impl SessionEffectExecutor {
    pub fn new(
        organisation_namespace: ObjectNamespace,
        notification_queue: Queue,
        commerce_queue: Queue,
    ) -> Self {
        Self {
            organisation_namespace,
            notification_queue,
            commerce_queue,
        }
    }

    async fn call_organisation(
        &self,
        organisation_id: &str,
        command: &lets_haggle_cloud_core::ApiCommand,
    ) -> Result<()> {
        let headers = Headers::new();
        headers
            .set(
                "X-User-Info",
                &serde_json::to_string(&User::internal("haggle-session-process-manager"))?,
            )
            .map_err(|error| anyhow!("Could not set organisation user header: {error}"))?;
        headers
            .set("Content-Type", "application/json")
            .map_err(|error| anyhow!("Could not set organisation content header: {error}"))?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(serde_json::to_string(command)?.into()));
        let request =
            Request::new_with_init(&format!("{DURABLE_OBJECT_BASE_URL}/api/command"), &init)
                .map_err(|error| anyhow!("Could not build organisation command: {error}"))?;
        let stub = self
            .organisation_namespace
            .get_by_name(organisation_id)
            .map_err(|error| anyhow!("Could not get organisation stub: {error}"))?;
        let mut response = stub
            .fetch_with_request(request)
            .await
            .map_err(|error| anyhow!("Organisation command could not complete: {error}"))?;
        let status = response.status_code();
        if !(200..300).contains(&status) {
            let detail = response.text().await.unwrap_or_default();
            return Err(anyhow!("Organisation command returned {status}: {detail}"));
        }
        Ok(())
    }
}

#[async_trait(?Send)]
impl EffectExecutor for SessionEffectExecutor {
    async fn execute(&self, effect: &Effect) -> Result<()> {
        match effect {
            Effect::CallOrganisation {
                organisation_id,
                command,
                ..
            } => self.call_organisation(organisation_id, command).await,
            Effect::SendNotification { message, .. } => self
                .notification_queue
                .send(message)
                .await
                .map_err(|error| anyhow!("Haggle notification queue send failed: {error}")),
            Effect::SendCommerce { message, .. } => self
                .commerce_queue
                .send(message)
                .await
                .map_err(|error| anyhow!("Haggle commerce queue send failed: {error}")),
        }
    }
}
