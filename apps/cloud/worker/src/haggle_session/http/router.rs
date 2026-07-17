use worker::{Method, Request, Response, Result};

use crate::haggle_session::{
    http::{
        middleware::extract_auth_context,
        routes::{command::handle_command, initialize::handle_initialize, query::handle_query},
        schemas::RouteOutcome,
    },
    setup::state::HaggleSessionServices,
};

pub struct RequestContext<'a> {
    pub services: &'a HaggleSessionServices,
}

pub async fn route_request(req: Request, services: &HaggleSessionServices) -> Result<RouteOutcome> {
    let method = req.method();
    let path = req.path();
    let ctx = RequestContext { services };

    match (method, path.as_str()) {
        (Method::Post, "/api/initialize") => {
            let Ok(user) = extract_auth_context(&req) else {
                return Ok(RouteOutcome::response(Response::error(
                    "Authentication context is required",
                    401,
                )?));
            };
            handle_initialize(req, ctx, user).await
        }
        (Method::Post, "/api/command") => {
            let Ok(user) = extract_auth_context(&req) else {
                return Ok(RouteOutcome::response(Response::error(
                    "Authentication context is required",
                    401,
                )?));
            };
            handle_command(req, ctx, user).await
        }
        (Method::Post, "/api/query") => {
            let Ok(user) = extract_auth_context(&req) else {
                return Ok(RouteOutcome::response(Response::error(
                    "Authentication context is required",
                    401,
                )?));
            };
            handle_query(req, ctx, user).await
        }
        _ => Ok(RouteOutcome::response(Response::error("Not Found", 404)?)),
    }
}
