use std::result::Result as StdResult;

use lets_haggle_cloud_core::{
    CustomerHaggleView, OwnerHaggleView, ParticipantRole, haggle_session_aggregate_id,
};
use lets_haggle_event_sourcing_rs::AggregateRepositoryTrait;
use lets_haggle_workers_shared::User;
use tracing::{info, warn};
use worker::{
    Request, Response, Result, State, WebSocket, WebSocketIncomingMessage, WebSocketPair,
};

use crate::haggle_session::{
    authorization::authorize_view,
    exceptions::AppError,
    http::middleware::extract_auth_context,
    read_side::read_models::haggle_session::{customer_view, owner_view},
    websocket::schemas::{SessionAttachment, SessionRealtimeMessage},
    write_side::domain::haggle_session::HaggleSession,
};

#[derive(Default)]
pub struct SessionWebSocketService;

impl SessionWebSocketService {
    pub async fn upgrade_connection(
        &self,
        req: Request,
        state: &State,
        repository: &dyn AggregateRepositoryTrait<HaggleSession>,
    ) -> Result<Response> {
        let Ok(user) = extract_auth_context(&req) else {
            return Response::error("Authentication context is required", 401);
        };
        let session_id = req
            .url()?
            .query_pairs()
            .find_map(|(key, value)| (key == "session_id").then(|| value.into_owned()))
            .ok_or_else(|| worker::Error::RustError("Session ID is required".to_string()))?;
        let session = match load(repository, &session_id) {
            Ok(session) => session,
            Err(response) => return Ok(response),
        };
        if let Err(error) = authorize_view(&session, &user) {
            return Ok(error.into());
        }
        let WebSocketPair { client, server } = WebSocketPair::new()?;
        state.accept_web_socket(&server);
        server.serialize_attachment(SessionAttachment {
            user: user.clone(),
            session_id,
        })?;
        send_snapshot(&server, &session, &user)?;
        info!(user_id = %user.user_id, "Haggle realtime connection opened");
        let mut response = Response::from_websocket(client)?;
        response
            .headers_mut()
            .set("Sec-WebSocket-Protocol", "lets-haggle")?;
        Ok(response)
    }

    pub fn handle_message(
        &self,
        ws: &WebSocket,
        message: WebSocketIncomingMessage,
        repository: &dyn AggregateRepositoryTrait<HaggleSession>,
    ) -> Result<()> {
        let is_ping = match message {
            WebSocketIncomingMessage::String(value) => value.contains("ping") || value == "ping",
            WebSocketIncomingMessage::Binary(_) => false,
        };
        if is_ping {
            ws.send_with_str(serde_json::to_string(&SessionRealtimeMessage::<()>::Pong)?)?;
            return Ok(());
        }
        let attachment = ws
            .deserialize_attachment::<SessionAttachment>()?
            .ok_or_else(|| worker::Error::RustError("Session attachment is missing".to_string()))?;
        let session = repository
            .load(&haggle_session_aggregate_id(&attachment.session_id).to_string())
            .map_err(|error| worker::Error::RustError(error.to_string()))?
            .ok_or_else(|| worker::Error::RustError("Haggle session not found".to_string()))?;
        send_snapshot(ws, &session, &attachment.user)
    }

    pub fn publish_snapshots(&self, state: &State, session: &HaggleSession) {
        for socket in state.get_websockets() {
            let Some(attachment) = socket
                .deserialize_attachment::<SessionAttachment>()
                .ok()
                .flatten()
            else {
                continue;
            };
            if let Err(error) = send_snapshot(&socket, session, &attachment.user) {
                warn!(error = %error, "Haggle snapshot could not be delivered");
            }
        }
    }
}

fn load(
    repository: &dyn AggregateRepositoryTrait<HaggleSession>,
    session_id: &str,
) -> StdResult<HaggleSession, Response> {
    match repository.load(&haggle_session_aggregate_id(session_id).to_string()) {
        Ok(Some(session)) => Ok(session),
        Ok(None) => Err(AppError::NotFound("Haggle session not found".to_string()).into()),
        Err(error) => Err(AppError::Internal(error.to_string()).into()),
    }
}

fn send_snapshot(ws: &WebSocket, session: &HaggleSession, user: &User) -> Result<()> {
    match authorize_view(session, user) {
        Ok(ParticipantRole::Customer) => {
            ws.send_with_str(serde_json::to_string(&SessionRealtimeMessage::<
                CustomerHaggleView,
            >::Snapshot {
                data: customer_view(session),
            })?)
        }
        Ok(ParticipantRole::Owner) => {
            ws.send_with_str(serde_json::to_string(&SessionRealtimeMessage::<
                OwnerHaggleView,
            >::Snapshot {
                data: owner_view(session),
            })?)
        }
        Err(_) => Ok(()),
    }
}
