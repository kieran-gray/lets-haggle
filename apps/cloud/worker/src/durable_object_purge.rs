use tracing::warn;
use worker::{Method, Request, Response, Result, State};

pub fn is_purge_request(req: &Request) -> bool {
    req.method() == Method::Delete && req.path() == "/api/internal/purge-storage"
}

pub async fn purge_storage(state: &State) -> Result<Response> {
    for websocket in state.get_websockets() {
        if let Err(error) = websocket.close(Some(1012), Some("Durable Object storage purged")) {
            warn!(%error, "Could not close websocket before Durable Object purge");
        }
    }

    state.storage().delete_all().await?;
    Response::empty()
}
