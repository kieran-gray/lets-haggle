pub mod observability;
pub mod workflows;

use lets_haggle_cloud_core::jobs::{CommerceQueueMessage, NotificationQueueMessage};
use lets_haggle_workers_shared::ConfigTrait;
use tracing::{Instrument, error, info_span};
use uuid::Uuid;
use worker::{Context, Env, MessageBatch, MessageExt, Request, Response, Result, event};

use crate::observability::setup_observability;
use crate::workflows::config::{NangoConfig, NotificationConfig};
use crate::workflows::haggle_checkout::consume as consume_haggle_checkout;
use crate::workflows::haggle_notification::consume as consume_haggle_notification;
use crate::workflows::stripe_catalog::consume as consume_stripe_catalog;

#[event(start)]
fn start() {
    setup_observability();
}

#[event(fetch)]
async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    if req.path() == "/health" {
        Response::ok("ok")
    } else {
        Response::error("Not Found", 404)
    }
}

#[event(queue)]
pub async fn main(
    message_batch: MessageBatch<serde_json::Value>,
    env: Env,
    _ctx: Context,
) -> Result<()> {
    let batch_id = Uuid::now_v7();
    async move {
        let queue = message_batch.queue();
        if queue.starts_with("lets-haggle-commerce-queue") {
            consume_commerce(message_batch, &env).await?;
        } else if queue.starts_with("lets-haggle-notification-queue") {
            let config = NotificationConfig::from_env(&env)
                .map_err(|error| worker::Error::RustError(error.to_string()))?;
            consume_notifications(message_batch, &env, &config).await?;
        } else {
            error!(%queue, "Received event batch for an unknown queue");
        }
        Ok(())
    }
    .instrument(info_span!("queue batch", batch_id = %batch_id))
    .await
}

async fn consume_commerce(batch: MessageBatch<serde_json::Value>, env: &Env) -> Result<()> {
    for message in batch.messages()? {
        let job: CommerceQueueMessage = match serde_json::from_value(message.body().clone()) {
            Ok(job) => job,
            Err(error) => {
                error!(%error, "Commerce payload could not be decoded; dropping message");
                message.ack();
                continue;
            }
        };
        match job {
            CommerceQueueMessage::PrepareStripeCheckout(job) => {
                let config = NangoConfig::from_env(env)
                    .map_err(|error| worker::Error::RustError(error.to_string()))?;
                match consume_haggle_checkout(env, &config, &job).await {
                    Ok(()) => message.ack(),
                    Err(error) if error.is_retryable() => {
                        error!(%error, "Checkout preparation will be retried");
                        message.retry();
                    }
                    Err(error) => {
                        error!(%error, reason_code = error.reason_code().unwrap_or("checkout_configuration"), "Checkout preparation needs merchant attention");
                        message.ack();
                    }
                }
            }
            CommerceQueueMessage::SynchronizeStripeCatalog(job) => {
                let config = NangoConfig::from_env(env)
                    .map_err(|error| worker::Error::RustError(error.to_string()))?;
                match consume_stripe_catalog(env, &config, &job).await {
                    Ok(()) => message.ack(),
                    Err(error) if error.is_retryable() => {
                        error!(%error, "Stripe catalog synchronization will be retried");
                        message.retry();
                    }
                    Err(error) => {
                        error!(%error, reason_code = error.reason_code().unwrap_or("catalog_unavailable"), "Stripe catalog synchronization needs attention");
                        message.ack();
                    }
                }
            }
        }
    }
    Ok(())
}

async fn consume_notifications(
    batch: MessageBatch<serde_json::Value>,
    env: &Env,
    config: &NotificationConfig,
) -> Result<()> {
    for message in batch.messages()? {
        let job: NotificationQueueMessage = match serde_json::from_value(message.body().clone()) {
            Ok(job) => job,
            Err(error) => {
                error!(%error, "Notification payload could not be decoded; dropping message");
                message.ack();
                continue;
            }
        };
        match consume_haggle_notification(env, config, &job).await {
            Ok(()) => message.ack(),
            Err(error) if error.is_retryable() => {
                error!(%error, "Notification delivery will be retried");
                message.retry();
            }
            Err(error) => {
                error!(%error, reason_code = error.reason_code().unwrap_or("notification_unavailable"), "Notification delivery needs attention");
                message.ack();
            }
        }
    }
    Ok(())
}
