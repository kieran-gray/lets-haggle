use worker::Router;

use crate::ingress::{
    AppState,
    api::{
        middleware::{authenticated, create_options_handler, websocket_authenticated},
        routes::{
            commands::handle_command,
            haggles::{
                handle_internal_customer_resume, handle_internal_embed,
                handle_internal_participant_command, handle_internal_participant_query,
                handle_internal_participant_websocket, handle_internal_session_request,
                handle_merchant_agreement,
            },
            offers::handle_public_offer,
            queries::handle_query,
            stripe_nango::{
                handle_nango_abort, handle_nango_reconnect, handle_nango_session,
                handle_nango_webhook,
            },
            websocket::{handle_org_websocket_connect, handle_session_websocket_connect},
        },
    },
};

pub fn create_router(app_state: AppState) -> Router<'static, AppState> {
    Router::with_data(app_state)
        .post_async("/api/v1/command", |req, ctx| {
            authenticated(handle_command, req, ctx)
        })
        .options("/api/v1/command", create_options_handler)
        .post_async("/api/v1/query", |req, ctx| {
            authenticated(handle_query, req, ctx)
        })
        .options("/api/v1/query", create_options_handler)
        .post_async("/api/v1/stripe/nango/session", |req, ctx| {
            authenticated(handle_nango_session, req, ctx)
        })
        .options("/api/v1/stripe/nango/session", create_options_handler)
        .post_async("/api/v1/stripe/nango/reconnect", |req, ctx| {
            authenticated(handle_nango_reconnect, req, ctx)
        })
        .options("/api/v1/stripe/nango/reconnect", create_options_handler)
        .post_async("/api/v1/stripe/nango/abort", |req, ctx| {
            authenticated(handle_nango_abort, req, ctx)
        })
        .options("/api/v1/stripe/nango/abort", create_options_handler)
        .post_async("/api/v1/stripe/nango/webhook", handle_nango_webhook)
        .get_async("/api/v1/public/offers/:offer_id", handle_public_offer)
        .get_async(
            "/api/v1/agreements/:agreement_id",
            handle_merchant_agreement,
        )
        .post_async("/api/v1/internal/embed", handle_internal_embed)
        .post_async(
            "/api/v1/internal/session-requests",
            handle_internal_session_request,
        )
        .post_async(
            "/api/v1/internal/haggles/:session_id/resume",
            handle_internal_customer_resume,
        )
        .post_async(
            "/api/v1/internal/haggles/:session_id/command",
            handle_internal_participant_command,
        )
        .post_async(
            "/api/v1/internal/haggles/:session_id/query",
            handle_internal_participant_query,
        )
        .on_async(
            "/api/v1/internal/haggles/:session_id/connect",
            handle_internal_participant_websocket,
        )
        .on_async("/api/v1/connect-org", |req, ctx| {
            websocket_authenticated(handle_org_websocket_connect, req, ctx)
        })
        .on_async("/api/v1/connect-session/:session_id", |req, ctx| {
            websocket_authenticated(handle_session_websocket_connect, req, ctx)
        })
}
