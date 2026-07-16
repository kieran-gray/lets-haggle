use tracing::{info, warn};
use worker::{Request, Response, Result, State, WebSocketPair};

use crate::organisation::{
    authorization::{Action, Authorizer, QueryAction, resolve_principal},
    http::middleware::extract_auth_context,
};

use super::schemas::WebSocketAttachment;

#[derive(Clone, Default)]
pub struct WebSocketService {
    authorizer: Authorizer,
}

impl WebSocketService {
    pub async fn upgrade_connection(&self, req: Request, state: &State) -> Result<Response> {
        let user = extract_auth_context(&req)?;

        let principal = resolve_principal(&user);

        if let Err(reason) = self
            .authorizer
            .authorize(&principal, &Action::Query(QueryAction::ListOffers))
        {
            return Response::error(reason.to_string(), 403);
        };

        info!(user_id = %user.user_id, "Connecting websocket");

        let Some(organisation_id) = user.organisation_id.clone() else {
            return Response::error("No active organisation", 403);
        };

        let WebSocketPair { client, server } = WebSocketPair::new()?;
        state.accept_web_socket(&server);

        server
            .serialize_attachment(WebSocketAttachment::new(user, organisation_id))
            .map_err(|e| {
                warn!(error = %e, "Failed to attach realtime state to websocket");
                worker::Error::RustError(
                    "Failure adding attachment to websocket connection".to_string(),
                )
            })?;

        let mut response = Response::from_websocket(client)?;
        response
            .headers_mut()
            .set("Sec-WebSocket-Protocol", "lets-haggle.app")?;
        Ok(response)
    }
}
