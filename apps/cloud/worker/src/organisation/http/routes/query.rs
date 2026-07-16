use lets_haggle_cloud_core::ApiQuery;
use lets_haggle_workers_shared::User;
use tracing::{error, info};
use worker::{Request, Response};

use crate::organisation::{
    http::{ApiResult, router::RequestContext},
    read_side::query_handler::QueryHandler,
};

pub async fn handle_query(
    mut req: Request,
    ctx: RequestContext<'_>,
    user: User,
) -> worker::Result<Response> {
    let query: ApiQuery = match req.json().await {
        Ok(q) => q,
        Err(e) => {
            error!(error = ?e, "Failed to parse ApiQuery");
            return Response::error("Failed to parse request body", 400);
        }
    };

    info!(query = ?query, user_id = %user.user_id, "Processing query");

    if let Some(caller_org) = user.organisation_id.as_deref()
        && query.organisation_id().as_str() != caller_org
    {
        error!(user_id = %user.user_id, "Query organisation does not match the authenticated caller");
        return Response::error("Organisation does not match the authenticated caller", 403);
    }

    let handler = QueryHandler::new(ctx.data.read_model());
    let result = handler.handle(query, &user);

    if let Err(ref err) = result {
        error!(error = %err, "Query execution failed");
    } else {
        info!("Query executed successfully");
    }

    Ok(ApiResult::from_json_result(result).into_response())
}
