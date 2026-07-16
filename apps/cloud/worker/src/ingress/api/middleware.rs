use lets_haggle_cloud_core::limits;
use lets_haggle_workers_shared::{CorsContext, auth_issuers, clients::worker_clients::auth::User};
use tracing::info;
use worker::{Request, Response, Result, RouteContext};

use crate::ingress::AppState;

fn body_within_limit(req: &Request, cors_context: &CorsContext) -> Result<Option<Response>> {
    let declared = req
        .headers()
        .get("Content-Length")
        .ok()
        .flatten()
        .and_then(|value| value.parse::<usize>().ok());
    if let Some(length) = declared
        && length > limits::MAX_REQUEST_BODY_BYTES
    {
        let response = Response::error("Payload too large", 413)?;
        return Ok(Some(cors_context.add_to_response(response)));
    }
    Ok(None)
}

#[allow(clippy::needless_pass_by_value)]
pub fn create_options_handler(
    req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    let cors_context = CorsContext::new(ctx.data.config.allowed_origins, &req);

    match cors_context.validate(&req) {
        Ok(_) => cors_context.preflight_response(),
        Err(response) => Ok(response),
    }
}

pub async fn authenticated<F, Fut>(
    handler: F,
    req: Request,
    ctx: RouteContext<AppState>,
) -> Result<Response>
where
    F: Fn(Request, RouteContext<AppState>, CorsContext, User) -> Fut,
    Fut: Future<Output = Result<Response>>,
{
    let cors_context = CorsContext::new(ctx.data.config.allowed_origins.clone(), &req);
    if let Err(response) = cors_context.validate(&req) {
        return Ok(response);
    }

    if let Some(response) = body_within_limit(&req, &cors_context)? {
        return Ok(response);
    }

    let Some(authorization) = req.headers().get("Authorization").ok().flatten() else {
        let response = Response::error("Unauthorised: Not Authenticated".to_string(), 401)?;
        return Ok(cors_context.add_to_response(response));
    };
    let user = match ctx
        .data
        .auth_service
        .authenticate(&authorization, vec![auth_issuers::CLERK.to_string()])
        .await
    {
        Ok(user) => user,
        Err(e) => {
            info!(error = ?e, "User verification failed");
            let response =
                Response::error("Unauthorised: User verification failed".to_string(), 403)?;
            return Ok(cors_context.add_to_response(response));
        }
    };

    handler(req, ctx, cors_context, user).await
}

pub async fn websocket_authenticated<F, Fut>(
    handler: F,
    req: Request,
    ctx: RouteContext<AppState>,
) -> Result<Response>
where
    F: Fn(Request, RouteContext<AppState>, CorsContext, User) -> Fut,
    Fut: Future<Output = Result<Response>>,
{
    const PROTOCOL_HEADER: &str = "base64url.bearer.authorization.lets-haggle.app.";

    let cors_context = CorsContext::new(ctx.data.config.allowed_origins.clone(), &req);
    if let Err(response) = cors_context.validate(&req) {
        return Ok(response);
    }

    let Some(protocols) = req.headers().get("Sec-WebSocket-Protocol").ok().flatten() else {
        let response = Response::error("Unauthorised: Not Authenticated".to_string(), 401)?;
        return Ok(cors_context.add_to_response(response));
    };

    let Some(authorization) = protocols
        .split(", ")
        .find(|proto| proto.starts_with(PROTOCOL_HEADER))
        .and_then(|proto| proto.strip_prefix(PROTOCOL_HEADER))
    else {
        let response = Response::error("Unauthorised: Not Authenticated".to_string(), 401)?;
        return Ok(cors_context.add_to_response(response));
    };

    let user = match ctx
        .data
        .auth_service
        .authenticate(authorization, vec![auth_issuers::CLERK.to_string()])
        .await
    {
        Ok(user) => user,
        Err(e) => {
            info!(error = ?e, "User verification failed");
            let response =
                Response::error("Unauthorised: User verification failed".to_string(), 403)?;
            return Ok(cors_context.add_to_response(response));
        }
    };

    handler(req, ctx, cors_context, user).await
}

pub async fn public<F, Fut>(
    handler: F,
    req: Request,
    ctx: RouteContext<AppState>,
) -> Result<Response>
where
    F: Fn(Request, RouteContext<AppState>, CorsContext) -> Fut,
    Fut: Future<Output = Result<Response>>,
{
    let cors_context = CorsContext::new(ctx.data.config.allowed_origins.clone(), &req);
    if let Err(response) = cors_context.validate(&req) {
        return Ok(response);
    }

    handler(req, ctx, cors_context).await
}
