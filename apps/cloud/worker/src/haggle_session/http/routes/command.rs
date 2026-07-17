use lets_haggle_cloud_core::{ApiCommand, HaggleSessionCommand, ResumeCustomerSessionResult};
use lets_haggle_workers_shared::User;
use worker::{Request, Response, Result};

use crate::haggle_session::{
    authorization::is_internal,
    exceptions::AppError,
    http::{router::RequestContext, schemas::RouteOutcome},
    read_side::read_models::haggle_session::participant_view,
    write_side::{application::SessionCommandOutcome, domain::haggle_session::HaggleSessionError},
};

pub async fn handle_command(
    mut req: Request,
    ctx: RequestContext<'_>,
    user: User,
) -> Result<RouteOutcome> {
    let command: ApiCommand = match req.json().await {
        Ok(value) => value,
        Err(_) => {
            return Ok(RouteOutcome::response(Response::error(
                "Haggle command is not valid",
                400,
            )?));
        }
    };
    let ApiCommand::HaggleSession(command) = command else {
        return Ok(RouteOutcome::response(Response::error(
            "Command does not belong to this haggle",
            400,
        )?));
    };
    let resume = matches!(&command, HaggleSessionCommand::ResumeCustomerSession { .. });
    match ctx
        .services
        .write_model()
        .command_processor
        .handle_command(command, &user)
    {
        Ok(SessionCommandOutcome::Applied(session)) => {
            let response = if resume && is_internal(&user) {
                Response::from_json(&ResumeCustomerSessionResult {
                    session_id: session.initialization().session_id.clone(),
                    organisation_id: session.initialization().organisation_id.clone(),
                    customer_participant_id: session
                        .initialization()
                        .customer_participant_id
                        .clone(),
                    token_version: session.customer_token_version(),
                })?
            } else if is_internal(&user) {
                Response::empty()?
            } else {
                Response::from_json(
                    &participant_view(&session, &user)
                        .map_err(|error| worker::Error::RustError(error.to_string()))?,
                )?
            };
            Ok(RouteOutcome::work(response, session))
        }
        Ok(SessionCommandOutcome::Expired(session)) => Ok(RouteOutcome::work(
            AppError::Gone(HaggleSessionError::SessionClosed.to_string()).into(),
            session,
        )),
        Err(error) => Ok(RouteOutcome::response(error.into())),
    }
}
