use lets_haggle_workers_shared::clients::DoNamespace;
use serde_json::json;
use worker::{Response, RouteContext};

use crate::{ingress::AppState, organisation::offer_id::parse_offer_id};

pub async fn handle_public_offer(
    _req: worker::Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    let Some(offer_id) = ctx.param("offer_id") else {
        return Response::error("Offer identifier is required", 400);
    };
    let parsed = match parse_offer_id(offer_id) {
        Ok(parsed) => parsed,
        Err(error) => return Response::error(error.to_string(), 400),
    };
    let mut do_response = ctx
        .data
        .do_client
        .send_public_query_with_body(
            DoNamespace::Org,
            &parsed.organisation_id,
            json!({ "offer_id": offer_id }),
            "/api/public-offer",
        )
        .await
        .map_err(|error| format!("Failed to read offer: {error}"))?;
    let status = do_response.status_code();
    let body = do_response.text().await?;
    let mut response = if body.is_empty() {
        Response::empty()?
    } else {
        Response::ok(body)?
    }
    .with_status(status);
    response.headers_mut().set("Cache-Control", "no-store")?;
    response
        .headers_mut()
        .set("Access-Control-Allow-Origin", "*")?;
    if (200..300).contains(&status) {
        response
            .headers_mut()
            .set("Content-Type", "application/json")?;
    }
    Ok(response)
}
