use lets_haggle_cloud_core::{ApiQuery, DoTarget};
use lets_haggle_workers_shared::{
    CorsContext,
    clients::{DoNamespace, worker_clients::auth::User},
};
use worker::{Request, Response, RouteContext};

use crate::ingress::{AppState, api::utils::ensure_org_matches};

pub async fn handle_query(
    mut req: Request,
    ctx: RouteContext<AppState>,
    cors_context: CorsContext,
    user: User,
) -> worker::Result<Response> {
    let query: ApiQuery = req
        .json()
        .await
        .map_err(|error| format!("Query is not valid: {error}"))?;
    ensure_org_matches(&user, &query.organisation_id())
        .map_err(|error| worker::Error::RustError(error.to_string()))?;
    let routing_key = query.routing_key();
    let namespace = match query.do_target() {
        DoTarget::Org => DoNamespace::Org,
        DoTarget::Session => DoNamespace::Session,
    };
    let mut upstream = ctx
        .data
        .do_client
        .send_query_with_body(namespace, &routing_key, &query, &user, "/api/query")
        .await
        .map_err(|error| format!("Could not send query: {error}"))?;
    let status = upstream.status_code();
    let body = upstream.text().await?;
    let mut response = Response::ok(body)?.with_status(status);
    response
        .headers_mut()
        .set("Content-Type", "application/json")?;
    Ok(cors_context.add_to_response(response))
}
