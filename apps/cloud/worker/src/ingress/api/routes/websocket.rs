use lets_haggle_workers_shared::{
    CorsContext, clients::DoNamespace, clients::worker_clients::auth::User,
};
use tracing::error;
use worker::{Request, Response, RouteContext};

use crate::ingress::AppState;

pub async fn handle_org_websocket_connect(
    req: Request,
    ctx: RouteContext<AppState>,
    cors_context: CorsContext,
    user: User,
) -> worker::Result<Response> {
    let Some(org_id) = user.organisation_id.as_deref() else {
        let error = "No active organisation";
        error!(user_id = %user.user_id, error);
        let response = Response::error(error.to_string(), 403)?;
        return Ok(cors_context.add_to_response(response));
    };

    let upgrade_header = req.headers().get("Upgrade");

    match upgrade_header {
        Ok(Some(header)) if header == "websocket" => (),
        _ => return Ok(Response::empty()?.with_status(426)),
    }

    let response = ctx
        .data
        .do_client
        .websocket_command(DoNamespace::Org, org_id, &user, "/websocket")
        .await
        .map_err(|e| format!("Failed to connect to organisation: {e}"))?;

    Ok(cors_context.add_to_response(response))
}

pub async fn handle_session_websocket_connect(
    req: Request,
    ctx: RouteContext<AppState>,
    cors_context: CorsContext,
    user: User,
) -> worker::Result<Response> {
    let Some(session_id) = ctx.param("session_id") else {
        return Ok(cors_context.add_to_response(Response::error("Session ID is required", 400)?));
    };
    match req.headers().get("Upgrade") {
        Ok(Some(header)) if header.eq_ignore_ascii_case("websocket") => (),
        _ => return Ok(Response::empty()?.with_status(426)),
    }
    let url = format!("/websocket?session_id={}", urlencoding::encode(session_id));
    let response = ctx
        .data
        .do_client
        .websocket_command(DoNamespace::Session, session_id, &user, &url)
        .await
        .map_err(|error| format!("Could not connect to haggle: {error}"))?;
    Ok(cors_context.add_to_response(response))
}
