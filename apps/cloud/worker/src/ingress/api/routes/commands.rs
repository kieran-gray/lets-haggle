use lets_haggle_cloud_core::{ApiCommand, DoTarget};
use lets_haggle_workers_shared::{
    CorsContext,
    clients::{DoNamespace, worker_clients::auth::User},
};
use tracing::error;
use worker::{Request, Response, RouteContext};

use crate::ingress::{
    AppState,
    api::{exceptions::ApiError, utils::ensure_org_matches},
};

pub async fn handle_command(
    mut req: Request,
    ctx: RouteContext<AppState>,
    cors_context: CorsContext,
    user: User,
) -> worker::Result<Response> {
    let command: ApiCommand =
        match req.json().await {
            Ok(command) => command,
            Err(error) => {
                error!(user_id = %user.user_id, error = ?error, "Could not parse command");
                return Ok(cors_context.add_to_response(Response::from(
                    ApiError::ValidationError("Command is not valid".into()),
                )));
            }
        };
    ensure_org_matches(&user, &command.organisation_id())
        .map_err(|error| worker::Error::RustError(error.to_string()))?;
    let routing_key = command.routing_key();
    let namespace = match command.do_target() {
        DoTarget::Org => DoNamespace::Org,
        DoTarget::Session => DoNamespace::Session,
    };
    let mut upstream = ctx
        .data
        .do_client
        .send_command(namespace, &routing_key, &command, &user, "/api/command")
        .await
        .map_err(|error| format!("Could not send command: {error}"))?;
    let status = upstream.status_code();
    let body = upstream.text().await?;
    let mut response = if body.is_empty() {
        Response::empty()?
    } else {
        Response::ok(body)?
    }
    .with_status(status);
    response
        .headers_mut()
        .set("Content-Type", "application/json")?;
    Ok(cors_context.add_to_response(response))
}
