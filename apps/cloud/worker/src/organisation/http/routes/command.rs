use lets_haggle_cloud_core::ApiCommand;
use lets_haggle_workers_shared::User;
use tracing::{error, info, warn};
use worker::{Request, Response};

use crate::organisation::http::{ApiResult, router::RequestContext};

pub async fn handle_command(
    mut req: Request,
    ctx: RequestContext<'_>,
    user: User,
) -> worker::Result<Response> {
    let command: ApiCommand = match req.json().await {
        Ok(command) => command,
        Err(error) => {
            error!(?error, "Could not parse Organisation command");
            return Response::error("Command is not valid", 400);
        }
    };
    info!(command = ?command, user_id = %user.user_id, "Processing command");
    if let Some(caller_org) = user.organisation_id.as_deref()
        && command.organisation_id() != caller_org
    {
        return Response::error("Organisation does not match the authenticated caller", 403);
    }
    let result = match command {
        ApiCommand::Offer(command) => ApiResult::from_json_result(
            ctx.data
                .write_model()
                .offer_command_processor
                .handle_command(command, user),
        ),
        ApiCommand::SessionRequest(command) => ApiResult::from_json_result(
            ctx.data
                .write_model()
                .session_request_command_processor
                .handle_command(command, user),
        ),
        ApiCommand::StripeCatalog(command) => ApiResult::from_json_result(
            ctx.data
                .write_model()
                .stripe_catalog_command_processor
                .handle_command(command, user),
        ),
        ApiCommand::StripeConnection(command) => ApiResult::from_json_result(
            ctx.data
                .write_model()
                .stripe_connection_command_processor
                .handle_command(command, user),
        ),
        ApiCommand::HaggleSession(_) => {
            return Response::error("Haggle commands belong to the Session", 400);
        }
    };
    let status = result.response().status_code();
    if result.is_success() {
        info!(status, "Command completed");
    } else if status >= 500 {
        error!(status, "Command needs attention");
    } else {
        warn!(status, "Command rejected");
    }
    Ok(result.into_response())
}
