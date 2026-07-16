pub mod authorization;
pub mod domain_event;
pub mod exceptions;
pub mod http;
pub mod offer_id;
pub mod read_side;
pub mod session_id;
pub mod setup;
pub mod websocket;
pub mod write_side;

use std::result::Result as StdResult;

use lets_haggle_cloud_core::{ApiQuery, RealtimeRequest, RealtimeResponse, RealtimeServerMessage};
use tracing::{error, info, warn};
use worker::{
    DurableObject, Env, Method, Request, Response, Result, State, WebSocket,
    WebSocketIncomingMessage, durable_object,
};

use crate::durable_object_purge::{is_purge_request, purge_storage};
use crate::organisation::{
    http::router::route_request,
    read_side::query_handler::QueryHandler,
    setup::state::OrganisationServices,
    websocket::{
        middleware::extract_attachment_from_websocket,
        schemas::{SubscriptionDelivery, WebSocketAttachment, parse_websocket_message},
        subscription_publisher::publish_subscriptions,
    },
    write_side::infrastructure::alarm_manager::AlarmManager,
};

#[durable_object]
pub struct Organisation {
    state: State,
    _env: Env,
    pub(crate) services: OrganisationServices,
    alarm_manager: AlarmManager,
}

impl DurableObject for Organisation {
    #[allow(clippy::panic)]
    fn new(state: State, env: Env) -> Self {
        let services = match OrganisationServices::from_worker_state(&state, &env) {
            Ok(s) => s,
            Err(err) => {
                error!(error = %err, "Could not initialize Organisation services");
                panic!("{}", err)
            }
        };

        let alarm_manager = AlarmManager::create(state.storage());

        Self {
            state,
            _env: env,
            services,
            alarm_manager,
        }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        if is_purge_request(&req) {
            return purge_storage(&self.state).await;
        }

        if req.path() == "/websocket" {
            return self
                .services
                .write_model()
                .websocket_service
                .upgrade_connection(req, &self.state)
                .await;
        }

        let triggers_work = matches!(req.method(), Method::Post) && req.path() == "/api/command";

        let result = route_request(req, &self.services).await?;

        let status = result.status_code();
        if status == 204 || (triggers_work && (200..300).contains(&status)) {
            self.alarm_manager
                .set_alarm(0)
                .await
                .map_err(|e| worker::Error::RustError(e.to_string()))?;
        }

        Ok(result)
    }

    async fn websocket_message(
        &self,
        ws: WebSocket,
        message: WebSocketIncomingMessage,
    ) -> Result<()> {
        let msg = parse_websocket_message(message)?;
        let correlation_id = msg.correlation_id;
        let response = match msg.request {
            RealtimeRequest::Ping => RealtimeResponse::success(
                correlation_id,
                Some(serde_json::Value::String("Pong".to_string())),
            ),
            RealtimeRequest::Subscribe {
                subscription_id,
                query,
            } => {
                let mut attachment = extract_attachment_from_websocket(&ws)?;
                info!(user_id = %attachment.user.user_id, "Processing message from WebSocket");
                if correlation_id.is_none() {
                    RealtimeResponse::error(None, "Subscribe requires a correlation id")
                } else {
                    match self.subscribe(&ws, &mut attachment, subscription_id, query) {
                        Ok(message) => RealtimeResponse::success(
                            correlation_id,
                            Some(serde_json::to_value(message).map_err(|e| {
                                worker::Error::RustError(format!(
                                    "Failed to serialize realtime response: {e}"
                                ))
                            })?),
                        ),
                        Err(error) => RealtimeResponse::error(correlation_id, error),
                    }
                }
            }
            RealtimeRequest::Unsubscribe { subscription_id } => {
                let mut attachment = extract_attachment_from_websocket(&ws)?;
                info!(user_id = %attachment.user.user_id, "Processing message from WebSocket");
                if correlation_id.is_none() {
                    RealtimeResponse::error(None, "Unsubscribe requires a correlation id")
                } else {
                    attachment.subscriptions.remove(&subscription_id);
                    match ws.serialize_attachment(&attachment) {
                        Ok(()) => RealtimeResponse::success(correlation_id, None),
                        Err(error) => RealtimeResponse::error(
                            correlation_id,
                            format!("Failed to store subscription state: {error}"),
                        ),
                    }
                }
            }
        };

        let response = serde_json::to_string(&response).map_err(|e| {
            worker::Error::RustError(format!("Failed to serialize realtime response: {e}"))
        })?;
        if let Err(error) = ws.send_with_str(response) {
            warn!(?error, "Failed to send realtime response");
        }
        Ok(())
    }

    async fn websocket_close(
        &self,
        _ws: WebSocket,
        _code: usize,
        _reason: String,
        _was_clean: bool,
    ) -> Result<()> {
        info!("Client disconnected");
        Ok(())
    }

    async fn alarm(&self) -> Result<Response> {
        info!("Alarm triggered");

        let alarm_services = self.services.alarm_processors();

        let sync_result = alarm_services
            .sync_projection_processor
            .process_projections();

        match &sync_result {
            Ok(outcome) if outcome.processed() => {
                let websockets = self.state.get_websockets();
                if let (Some(sequence_before), Some(sequence_after)) =
                    (outcome.starting_sequence, outcome.ending_sequence)
                    && !websockets.is_empty()
                {
                    match alarm_services
                        .subscription_event_reader
                        .events_in_range(sequence_before, sequence_after)
                    {
                        Ok(events) => {
                            if let Err(e) = publish_subscriptions(
                                &websockets,
                                &events,
                                sequence_after,
                                self.services.read_model(),
                            ) {
                                error!(error = %e, "Failed to publish realtime query snapshots");
                            }
                        }
                        Err(e) => {
                            error!(error = %e, "Failed to load projected events for realtime publication");
                        }
                    }
                }
            }
            Ok(_) => (),
            Err(e) => error!(error = %e, "Error in sync projection processing"),
        }

        let process_mgmt = self.services.process_management();
        let process_manager_result = process_mgmt.process_manager.on_alarm().await;
        if let Err(ref e) = process_manager_result {
            error!(error = %e, "Error in process manager alarm handling");
        }

        if sync_result.is_err() || process_manager_result.is_err() {
            return Err(worker::Error::RustError(
                "Error in alarm handling".to_string(),
            ));
        }

        let ending_sequence = sync_result
            .as_ref()
            .ok()
            .and_then(|outcome| outcome.ending_sequence);
        let has_unprocessed_events = match ending_sequence {
            Some(ending_sequence) => alarm_services
                .sync_projection_processor
                .has_unprocessed_events_after(ending_sequence)
                .map_err(|e| worker::Error::RustError(e.to_string()))?,
            None => false,
        };

        if has_unprocessed_events {
            info!("Scheduling follow-up alarm to process events generated by process manager");
            self.alarm_manager
                .set_alarm(0)
                .await
                .map_err(|e| worker::Error::RustError(e.to_string()))?;
        }

        Response::empty()
    }
}

impl Organisation {
    fn subscribe(
        &self,
        ws: &WebSocket,
        attachment: &mut WebSocketAttachment,
        subscription_id: String,
        query: ApiQuery,
    ) -> StdResult<RealtimeServerMessage, String> {
        let subscription = attachment.validate_subscription(&subscription_id, &query)?;
        if subscription.delivery != SubscriptionDelivery::Snapshot {
            return Err("Subscription delivery mode is not implemented".to_string());
        }

        let data = QueryHandler::new(self.services.read_model())
            .handle(query, &attachment.user)
            .map_err(|e| e.to_string())?;
        let seq = self
            .services
            .alarm_processors()
            .sync_projection_processor
            .projected_sequence()
            .map_err(|e| e.to_string())?;

        attachment
            .subscriptions
            .insert(subscription_id.clone(), subscription);
        ws.serialize_attachment(attachment)
            .map_err(|e| format!("Failed to store subscription state: {e}"))?;

        Ok(RealtimeServerMessage::Snapshot {
            subscription_id,
            seq,
            data,
        })
    }
}
