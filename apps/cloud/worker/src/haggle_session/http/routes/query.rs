use lets_haggle_cloud_core::ApiQuery;
use lets_haggle_workers_shared::User;
use worker::{Request, Response, Result};

use crate::haggle_session::{
    http::{router::RequestContext, schemas::RouteOutcome},
    read_side::query_handler::QueryHandler,
};

pub async fn handle_query(
    mut req: Request,
    ctx: RequestContext<'_>,
    user: User,
) -> Result<RouteOutcome> {
    let query: ApiQuery = match req.json().await {
        Ok(value) => value,
        Err(_) => {
            return Ok(RouteOutcome::response(Response::error(
                "Haggle query is not valid",
                400,
            )?));
        }
    };
    let ApiQuery::HaggleSession(query) = query else {
        return Ok(RouteOutcome::response(Response::error(
            "Query does not belong to this haggle",
            400,
        )?));
    };
    let result = QueryHandler::new(ctx.services.read_model()).handle(query, &user);
    match result {
        Ok(value) => Ok(RouteOutcome::response(Response::from_json(&value)?)),
        Err(error) => Ok(RouteOutcome::response(error.into())),
    }
}
