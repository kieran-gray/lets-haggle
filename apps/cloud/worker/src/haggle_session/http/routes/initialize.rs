use lets_haggle_cloud_core::SessionInitialization;
use lets_haggle_workers_shared::User;
use worker::{Request, Response, Result};

use crate::haggle_session::{
    http::{router::RequestContext, schemas::RouteOutcome},
    read_side::read_models::haggle_session::owner_view,
};

pub async fn handle_initialize(
    mut req: Request,
    ctx: RequestContext<'_>,
    user: User,
) -> Result<RouteOutcome> {
    let initialization: SessionInitialization = match req.json().await {
        Ok(value) => value,
        Err(_) => {
            return Ok(RouteOutcome::response(Response::error(
                "Session initialization is not valid",
                400,
            )?));
        }
    };
    let session_id = initialization.session_id.clone();
    match ctx
        .services
        .write_model()
        .command_processor
        .initialize(initialization, &user)
    {
        Ok(session) => {
            let response = Response::from_json(&owner_view(&session))?;
            let mut outcome = RouteOutcome::work(response, session);
            outcome.session_id = Some(session_id);
            Ok(outcome)
        }
        Err(error) => Ok(RouteOutcome::response(error.into())),
    }
}
