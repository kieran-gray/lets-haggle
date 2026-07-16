use worker::{Method, Request, Response, Result};

use crate::organisation::{
    http::{
        middleware::with_auth_context,
        routes::{
            command::handle_command,
            public_offer::{handle_public_offer, handle_session_offer},
            query::handle_query,
        },
    },
    setup::state::OrganisationServices,
};

pub struct RequestContext<'a> {
    pub data: &'a OrganisationServices,
}

impl<'a> RequestContext<'a> {
    pub fn new(data: &'a OrganisationServices) -> Self {
        Self { data }
    }
}

pub async fn route_request(req: Request, services: &OrganisationServices) -> Result<Response> {
    let method = req.method();
    let path = req.path();
    let ctx = RequestContext::new(services);

    match (method, path.as_str()) {
        (Method::Post, "/api/command") => with_auth_context(handle_command, req, ctx).await,
        (Method::Post, "/api/query") => with_auth_context(handle_query, req, ctx).await,
        (Method::Post, "/api/public-offer") => handle_public_offer(req, ctx).await,
        (Method::Post, "/api/session-offer") => {
            with_auth_context(handle_session_offer, req, ctx).await
        }
        _ => Response::error("Not Found", 404),
    }
}
