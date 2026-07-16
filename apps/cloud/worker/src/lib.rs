pub mod durable_object_purge;
pub mod haggle_session;
pub mod ingress;
pub mod organisation;
pub mod schema;

use serde_json::json;
use tracing::{Instrument, error, info, info_span};
use uuid::Uuid;
use worker::{Context, Env, Request, Response, Result, event};

use crate::ingress::{AppState, api::router::create_router, setup_observability};

#[event(start)]
fn start() {
    setup_observability();
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let request_id = Uuid::now_v7();
    async move {
        info!(method = %req.method(), path = %req.path(), "START");
        let app_state = match AppState::from_env(&env) {
            Ok(app_state) => app_state,
            Err(err) => {
                error!(error = ?err, "Could not create app state");
                return Ok(Response::from_json(&json!({
                    "message": format!("Could not create app state: {err}")
                }))?
                .with_status(500));
            }
        };
        let result = create_router(app_state).run(req, env).await;
        match &result {
            Ok(response) => info!(status = response.status_code(), "SUCCESS"),
            Err(error) => error!(error = ?error, "REQUEST_ERROR"),
        }
        result
    }
    .instrument(info_span!("request", request_id = %request_id))
    .await
}
