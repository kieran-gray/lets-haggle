use lets_haggle_cloud_core::{
    ApiCommand, ApiQuery, DoTarget, HaggleSessionCommand, HaggleSessionQuery, parse_agreement_id,
};
use lets_haggle_workers_shared::{User, clients::DoNamespace};
use serde::Deserialize;
use serde_json::json;
use worker::{Request, Response, RouteContext};

use crate::{ingress::AppState, organisation::offer_id::parse_offer_id};

const GATEWAY_HEADER: &str = "X-Lets-Haggle-Gateway";

#[derive(Deserialize)]
struct EmbedRequest {
    offer_id: String,
    origin: String,
}

#[derive(Deserialize)]
struct ParticipantCommandRequest {
    participant_id: String,
    token_version: u64,
    command: ApiCommand,
}

#[derive(Deserialize)]
struct ParticipantQueryRequest {
    participant_id: String,
    token_version: u64,
    query: ApiQuery,
}

#[derive(Deserialize)]
struct ResumeRequest {
    command_id: String,
    resume_secret_hash: String,
}

pub async fn handle_internal_embed(
    mut req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    if !internal_gateway_allowed(&req, &ctx) {
        return Response::error("Internal gateway authentication is required", 401);
    }
    let request: EmbedRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => return Response::error("Embed request is not valid", 400),
    };
    let Ok(parsed) = parse_offer_id(&request.offer_id) else {
        return Response::error("Offer not found", 404);
    };
    let user = User::internal("widget-gateway");
    let response = ctx
        .data
        .do_client
        .send_query_with_body(
            DoNamespace::Org,
            &parsed.organisation_id,
            json!({ "offer_id": request.offer_id, "origin": request.origin }),
            &user,
            "/api/session-offer",
        )
        .await
        .map_err(|error| format!("Offer authorization could not complete: {error}"))?;
    proxy(response).await
}

pub async fn handle_merchant_agreement(
    req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    let Some(organisation_id) = merchant_organisation(&req, &ctx) else {
        return Response::error("Agreement not found", 404);
    };
    let Some(requested_agreement_id) = ctx.param("agreement_id") else {
        return Response::error("Agreement not found", 404);
    };
    let Some((session_id, agreement_version)) = parse_agreement_id(requested_agreement_id) else {
        return Response::error("Agreement not found", 404);
    };
    let query = ApiQuery::HaggleSession(HaggleSessionQuery::GetMerchantAgreement {
        organisation_id,
        session_id: session_id.clone(),
        agreement_id: requested_agreement_id.clone(),
    });
    if agreement_version == 0 {
        return Response::error("Agreement not found", 404);
    }
    let response = ctx
        .data
        .do_client
        .send_query_with_body(
            DoNamespace::Session,
            &session_id,
            &query,
            &User::internal("merchant-agreement-api"),
            "/api/query",
        )
        .await
        .map_err(|error| format!("Agreement lookup could not complete: {error}"))?;
    proxy(response).await
}

pub async fn handle_internal_session_request(
    mut req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    if !internal_gateway_allowed(&req, &ctx) {
        return Response::error("Internal gateway authentication is required", 401);
    }
    let command: ApiCommand = match req.json().await {
        Ok(command) => command,
        Err(_) => return Response::error("Session request is not valid", 400),
    };
    if !matches!(command, ApiCommand::SessionRequest(_)) || command.do_target() != DoTarget::Org {
        return Response::error("Session request is not valid", 400);
    }
    let response = ctx
        .data
        .do_client
        .send_command(
            DoNamespace::Org,
            &command.routing_key(),
            &command,
            &User::internal("widget-gateway"),
            "/api/command",
        )
        .await
        .map_err(|error| format!("Session request could not complete: {error}"))?;
    proxy(response).await
}

pub async fn handle_internal_customer_resume(
    mut req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    if !internal_gateway_allowed(&req, &ctx) {
        return Response::error("Internal gateway authentication is required", 401);
    }
    let request: ResumeRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => return Response::error("Resume request is not valid", 400),
    };
    let Some(session_id) = ctx.param("session_id") else {
        return Response::error("Session ID is required", 400);
    };
    let command = ApiCommand::HaggleSession(HaggleSessionCommand::ResumeCustomerSession {
        organisation_id: String::new(),
        session_id: session_id.clone(),
        command_id: request.command_id,
        resume_secret_hash: request.resume_secret_hash,
        next_token_version: 2,
    });
    let response = ctx
        .data
        .do_client
        .send_command(
            DoNamespace::Session,
            session_id,
            &command,
            &User::internal("widget-resume"),
            "/api/command",
        )
        .await
        .map_err(|error| format!("Haggle resume could not complete: {error}"))?;
    proxy(response).await
}

pub async fn handle_internal_participant_command(
    mut req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    if !internal_gateway_allowed(&req, &ctx) {
        return Response::error("Internal gateway authentication is required", 401);
    }
    let request: ParticipantCommandRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => return Response::error("Haggle command is not valid", 400),
    };
    let Some(session_id) = ctx.param("session_id") else {
        return Response::error("Session ID is required", 400);
    };
    if request.command.do_target() != DoTarget::Session
        || request.command.routing_key() != *session_id
    {
        return Response::error("Haggle command does not match this session", 400);
    }
    let user = customer_user(
        &request.command.organisation_id(),
        request.participant_id,
        request.token_version,
    );
    let response = ctx
        .data
        .do_client
        .send_command(
            DoNamespace::Session,
            session_id,
            &request.command,
            &user,
            "/api/command",
        )
        .await
        .map_err(|error| format!("Haggle command could not complete: {error}"))?;
    proxy(response).await
}

pub async fn handle_internal_participant_query(
    mut req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    if !internal_gateway_allowed(&req, &ctx) {
        return Response::error("Internal gateway authentication is required", 401);
    }
    let request: ParticipantQueryRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => return Response::error("Haggle query is not valid", 400),
    };
    let Some(session_id) = ctx.param("session_id") else {
        return Response::error("Session ID is required", 400);
    };
    if request.query.do_target() != DoTarget::Session || request.query.routing_key() != *session_id
    {
        return Response::error("Haggle query does not match this session", 400);
    }
    let user = customer_user(
        &request.query.organisation_id(),
        request.participant_id,
        request.token_version,
    );
    let response = ctx
        .data
        .do_client
        .send_query_with_body(
            DoNamespace::Session,
            session_id,
            &request.query,
            &user,
            "/api/query",
        )
        .await
        .map_err(|error| format!("Haggle query could not complete: {error}"))?;
    proxy(response).await
}

pub async fn handle_internal_participant_websocket(
    req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    if !internal_gateway_allowed(&req, &ctx) {
        return Response::error("Internal gateway authentication is required", 401);
    }
    let Some(session_id) = ctx.param("session_id") else {
        return Response::error("Session ID is required", 400);
    };
    match req.headers().get("Upgrade") {
        Ok(Some(value)) if value.eq_ignore_ascii_case("websocket") => (),
        _ => return Ok(Response::empty()?.with_status(426)),
    }
    let organisation_id = req
        .headers()
        .get("X-Lets-Haggle-Organisation")?
        .ok_or_else(|| worker::Error::RustError("Organisation claim is required".to_string()))?;
    let participant_id = req
        .headers()
        .get("X-Lets-Haggle-Participant")?
        .ok_or_else(|| worker::Error::RustError("Participant claim is required".to_string()))?;
    let token_version = req
        .headers()
        .get("X-Lets-Haggle-Token-Version")?
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or_else(|| worker::Error::RustError("Token version claim is required".to_string()))?;
    let user = customer_user(&organisation_id, participant_id, token_version);
    ctx.data
        .do_client
        .websocket_command(
            DoNamespace::Session,
            session_id,
            &user,
            &format!("/websocket?session_id={}", urlencoding::encode(session_id)),
        )
        .await
        .map_err(|error| format!("Could not connect to haggle: {error}").into())
}

fn internal_gateway_allowed(req: &Request, ctx: &RouteContext<AppState>) -> bool {
    let expected = &ctx.data.config.haggle_gateway_secret;
    let provided = req
        .headers()
        .get(GATEWAY_HEADER)
        .ok()
        .flatten()
        .unwrap_or_default();
    constant_time_eq(provided.as_bytes(), expected.as_bytes())
}

fn merchant_organisation(req: &Request, ctx: &RouteContext<AppState>) -> Option<String> {
    let header = req.headers().get("Authorization").ok().flatten()?;
    let provided = header.strip_prefix("Bearer ")?;
    if provided.len() < 24 || provided.len() > 256 {
        return None;
    }
    ctx.data
        .config
        .merchant_agreement_keys
        .iter()
        .find(|configured| constant_time_eq(provided.as_bytes(), configured.key.as_bytes()))
        .map(|configured| configured.organisation_id.clone())
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right.iter())
        .fold(0_u8, |difference, (left, right)| {
            difference | (left ^ right)
        })
        == 0
}

fn customer_user(organisation_id: &str, participant_id: String, token_version: u64) -> User {
    User {
        user_id: participant_id,
        email: None,
        phone_number: None,
        first_name: None,
        last_name: None,
        name: None,
        organisation_id: Some(organisation_id.to_string()),
        organisation_role: Some(format!("haggle:customer:{token_version}")),
    }
}

async fn proxy(mut upstream: Response) -> worker::Result<Response> {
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
    response.headers_mut().set("Cache-Control", "no-store")?;
    Ok(response)
}
