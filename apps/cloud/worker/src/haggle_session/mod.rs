pub mod authorization;
pub mod exceptions;
pub mod http;
pub mod read_side;
pub mod setup;
pub mod websocket;
pub mod write_side;

use chrono::DateTime;
use lets_haggle_cloud_core::{HaggleLifecycle, haggle_session_aggregate_id};
use tracing::{error, info};
use worker::{
    DurableObject, Env, Request, Response, Result, State, WebSocket, WebSocketIncomingMessage,
    durable_object,
};

use crate::{
    durable_object_purge::{is_purge_request, purge_storage},
    haggle_session::{
        http::router::route_request, setup::state::HaggleSessionServices,
        write_side::infrastructure::AlarmManager,
    },
};

#[durable_object]
pub struct HaggleSessionDurableObject {
    state: State,
    services: HaggleSessionServices,
    alarm_manager: AlarmManager,
}

impl DurableObject for HaggleSessionDurableObject {
    #[allow(clippy::panic)]
    fn new(state: State, env: Env) -> Self {
        let services = match HaggleSessionServices::from_worker_state(&state, &env) {
            Ok(services) => services,
            Err(error) => {
                error!(%error, "Could not initialize HaggleSession services");
                panic!("{error:#}")
            }
        };
        let alarm_manager = AlarmManager::create(state.storage());
        Self {
            state,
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
                .upgrade_connection(
                    req,
                    &self.state,
                    self.services.read_model().aggregate_repository.as_ref(),
                )
                .await;
        }

        let outcome = route_request(req, &self.services).await?;
        if let Some(session_id) = outcome.session_id {
            self.state.storage().put("session_id", session_id).await?;
        }
        if outcome.triggers_work {
            self.alarm_manager
                .set_alarm(0)
                .await
                .map_err(|error| worker::Error::RustError(error.to_string()))?;
        }
        if let Some(session) = outcome.snapshot.as_ref() {
            self.services
                .write_model()
                .websocket_service
                .publish_snapshots(&self.state, session);
        }
        Ok(outcome.response)
    }

    async fn websocket_message(
        &self,
        ws: WebSocket,
        message: WebSocketIncomingMessage,
    ) -> Result<()> {
        self.services
            .write_model()
            .websocket_service
            .handle_message(
                &ws,
                message,
                self.services.read_model().aggregate_repository.as_ref(),
            )
    }

    async fn websocket_close(
        &self,
        _ws: WebSocket,
        _code: usize,
        _reason: String,
        _was_clean: bool,
    ) -> Result<()> {
        Ok(())
    }

    async fn alarm(&self) -> Result<Response> {
        info!("HaggleSession alarm triggered");
        let Some(session_id) = self.state.storage().get::<String>("session_id").await? else {
            return Response::empty();
        };
        match self
            .services
            .write_model()
            .command_processor
            .expire(&session_id)
        {
            Ok(Some(session)) => self
                .services
                .write_model()
                .websocket_service
                .publish_snapshots(&self.state, &session),
            Ok(None) => {}
            Err(error) => {
                return Err(worker::Error::RustError(format!(
                    "Haggle expiry could not be applied: {error}"
                )));
            }
        }
        let process_manager = &self.services.process_management().process_manager;
        if let Err(error) = process_manager.on_alarm().await {
            return Err(worker::Error::RustError(format!(
                "Haggle process manager could not complete: {error:#}"
            )));
        }
        if process_manager
            .has_pending_work()
            .map_err(|error| worker::Error::RustError(error.to_string()))?
        {
            self.alarm_manager
                .set_alarm(0)
                .await
                .map_err(|error| worker::Error::RustError(error.to_string()))?;
            return Response::empty();
        }
        let session = self
            .services
            .read_model()
            .aggregate_repository
            .load(&haggle_session_aggregate_id(&session_id).to_string());
        if let Ok(Some(session)) = session
            && session.lifecycle() == HaggleLifecycle::Active
            && let Ok(deadline) = DateTime::parse_from_rfc3339(&session.initialization().expires_at)
        {
            self.alarm_manager
                .set_alarm_at(deadline.to_utc())
                .await
                .map_err(|error| worker::Error::RustError(error.to_string()))?;
        }
        Response::empty()
    }
}
