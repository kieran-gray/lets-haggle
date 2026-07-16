use lets_haggle_cloud_core::offer_aggregate_id;
use lets_haggle_workers_shared::User;
use serde::Deserialize;
use worker::{Request, Response};

use crate::organisation::{
    exceptions::AppError,
    http::{ApiResult, router::RequestContext},
};

#[derive(Deserialize)]
struct PublicOfferRequest {
    offer_id: String,
}

#[derive(Deserialize)]
struct SessionOfferRequest {
    offer_id: String,
    origin: String,
}

pub async fn handle_public_offer(
    mut req: Request,
    ctx: RequestContext<'_>,
) -> worker::Result<Response> {
    let request: PublicOfferRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => return Response::error("Offer identifier is required", 400),
    };
    let result = (|| {
        let aggregate_id = offer_aggregate_id(&request.offer_id).to_string();
        let offer = ctx
            .data
            .read_model()
            .offer_aggregate_repository
            .load(&aggregate_id)?
            .filter(|offer| offer.offer_id() == request.offer_id)
            .ok_or_else(|| AppError::NotFound("Offer not found".to_string()))?;
        offer
            .public_view()?
            .ok_or_else(|| AppError::NotFound("Offer is not active".to_string()))
    })();
    Ok(ApiResult::from_json_result(result).into_response())
}

pub async fn handle_session_offer(
    mut req: Request,
    ctx: RequestContext<'_>,
    user: User,
) -> worker::Result<Response> {
    if !user.user_id.starts_with("lets-haggle-internal") {
        return Response::error("Internal authorization is required", 403);
    }
    let request: SessionOfferRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => return Response::error("Offer request is not valid", 400),
    };
    let result = (|| {
        let aggregate_id = offer_aggregate_id(&request.offer_id).to_string();
        let offer = ctx
            .data
            .read_model()
            .offer_aggregate_repository
            .load(&aggregate_id)?
            .filter(|offer| offer.offer_id() == request.offer_id)
            .ok_or_else(|| AppError::NotFound("Offer not found".to_string()))?;
        if !offer
            .configuration()
            .allowed_origins
            .iter()
            .any(|origin| origin == &request.origin)
        {
            return Err(AppError::Forbidden(
                "This origin is not allowed for the offer".to_string(),
            ));
        }
        offer
            .public_view()?
            .ok_or_else(|| AppError::NotFound("Offer is not active".to_string()))
    })();
    Ok(ApiResult::from_json_result(result).into_response())
}
