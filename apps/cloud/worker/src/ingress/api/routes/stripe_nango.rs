use std::collections::BTreeMap;

use lets_haggle_cloud_core::{
    ApiCommand, ApiQuery, StripeCatalogCommand, StripeConnectionCommand, StripeConnectionQuery,
    StripeConnectionState, StripeEnvironment, stripe_connection_aggregate_id,
};
use lets_haggle_workers_shared::{
    CorsContext, User,
    clients::{
        DoNamespace, NangoConnectSessionRequest, NangoIntegrationConfigDefaults,
        NangoReconnectSessionRequest, WorkerNangoClient,
    },
};
use serde::Deserialize;
use tracing::{error, info, warn};
use uuid::Uuid;
use worker::{Request, Response, RouteContext};

use crate::{
    ingress::{
        AppState,
        api::{exceptions::ApiError, utils::ensure_org_matches, webhook::verify_hmac_sha256},
    },
    organisation::read_side::read_models::stripe_connections::StripeConnectionIntegrationReadModel,
};

const NANGO_SIGNATURE_HEADER: &str = "X-Nango-Hmac-Sha256";
const STRIPE_ACCOUNT_PATH: &str = "/v1/account";

#[derive(Deserialize)]
pub struct StripeNangoSessionRequest {
    environment: StripeEnvironment,
}

#[derive(Deserialize)]
pub struct StripeNangoReconnectRequest {
    environment: StripeEnvironment,
    stripe_connection_id: Uuid,
}

#[derive(Deserialize)]
pub struct StripeNangoAbortRequest {
    environment: StripeEnvironment,
    stripe_connection_id: Uuid,
    reason: StripeNangoAbortReason,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum StripeNangoAbortReason {
    WindowClosed,
    PopupBlocked,
    AuthorizationFailed,
}

impl StripeNangoAbortReason {
    fn error_code(&self) -> &'static str {
        match self {
            Self::WindowClosed => "authorization_cancelled",
            Self::PopupBlocked => "popup_blocked",
            Self::AuthorizationFailed => "authorization_failed",
        }
    }
}

#[derive(Deserialize)]
struct NangoWebhook {
    #[serde(default, rename = "type")]
    event_type: Option<String>,
    #[serde(default)]
    operation: Option<String>,
    #[serde(default)]
    success: Option<bool>,
    #[serde(default, rename = "connectionId")]
    connection_id: Option<String>,
    #[serde(default, rename = "providerConfigKey")]
    provider_config_key: Option<String>,
    #[serde(default)]
    tags: Option<NangoTags>,
}

#[derive(Deserialize)]
struct NangoTags {
    #[serde(default)]
    organization_id: Option<String>,
    #[serde(default)]
    stripe_connection_id: Option<Uuid>,
    #[serde(default)]
    stripe_environment: Option<StripeEnvironment>,
}

#[derive(Deserialize)]
struct StripeAccount {
    id: String,
    business_profile: Option<StripeBusinessProfile>,
    settings: Option<StripeAccountSettings>,
    email: Option<String>,
}

#[derive(Deserialize)]
struct StripeBusinessProfile {
    name: Option<String>,
}

#[derive(Deserialize)]
struct StripeAccountSettings {
    dashboard: Option<StripeDashboardSettings>,
}

#[derive(Deserialize)]
struct StripeDashboardSettings {
    display_name: Option<String>,
}

impl StripeAccount {
    fn display_name(&self) -> String {
        [
            self.business_profile
                .as_ref()
                .and_then(|profile| profile.name.as_deref()),
            self.settings
                .as_ref()
                .and_then(|settings| settings.dashboard.as_ref())
                .and_then(|dashboard| dashboard.display_name.as_deref()),
            self.email.as_deref(),
            Some(self.id.as_str()),
        ]
        .into_iter()
        .flatten()
        .find(|value| !value.trim().is_empty())
        .map(|value| value.chars().take(120).collect())
        .unwrap_or_else(|| self.id.clone())
    }
}

struct WebhookContext {
    organisation_id: String,
    stripe_connection_id: Uuid,
    environment: StripeEnvironment,
    provider_config_key: String,
    nango_connection_id: String,
}

pub async fn handle_nango_session(
    mut req: Request,
    ctx: RouteContext<AppState>,
    cors_context: CorsContext,
    user: User,
) -> worker::Result<Response> {
    let request: StripeNangoSessionRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => {
            return api_error(
                &cors_context,
                ApiError::ValidationError("Stripe environment is required".into()),
            );
        }
    };
    let organisation_id = match active_organisation(&user) {
        Ok(organisation_id) => organisation_id,
        Err(api_error_value) => return api_error(&cors_context, api_error_value),
    };
    let stripe_connection_id =
        stripe_connection_aggregate_id(&organisation_id, request.environment);
    let command = StripeConnectionCommand::InitiateStripeConnection {
        organisation_id: organisation_id.clone(),
        environment: request.environment,
    };
    if let Some(response) = dispatch_command(
        &ctx,
        &user,
        &organisation_id,
        ApiCommand::StripeConnection(command),
    )
    .await?
    {
        return Ok(cors_context.add_to_response(response));
    }

    let provider = ctx
        .data
        .config
        .nango
        .integration_id(request.environment)
        .to_string();
    let integrations_config_defaults = nango_connection_defaults(
        &provider,
        ctx.data.config.nango.app_domain(request.environment),
        ctx.data.config.nango.stripe_webhook_url.as_deref(),
    );
    let tags = BTreeMap::from([
        ("end_user_id".into(), user.user_id.clone()),
        ("organization_id".into(), organisation_id.clone()),
        (
            "stripe_connection_id".into(),
            stripe_connection_id.to_string(),
        ),
        (
            "stripe_environment".into(),
            request.environment.as_str().to_string(),
        ),
    ]);
    let nango = WorkerNangoClient::with_base_url(
        ctx.data.config.nango.secret_key.clone(),
        ctx.data.config.nango.api_base_url.clone(),
    );
    let session = match nango
        .create_connect_session(&NangoConnectSessionRequest {
            tags,
            allowed_integrations: vec![provider.clone()],
            integrations_config_defaults,
        })
        .await
    {
        Ok(session) => session,
        Err(nango_error) => {
            warn!(
                stripe_connection_id = %stripe_connection_id,
                error = %nango_error,
                "Could not create Stripe authorization session"
            );
            mark_connection_failed(
                &ctx,
                &organisation_id,
                stripe_connection_id,
                "connect_session_failed",
            )
            .await;
            return api_error(
                &cors_context,
                ApiError::InternalServerError("Stripe authorization could not be started".into()),
            );
        }
    };

    json_response(
        &cors_context,
        &serde_json::json!({
            "token": session.token,
            "provider": provider,
            "stripe_connection_id": stripe_connection_id,
        }),
    )
}

pub async fn handle_nango_reconnect(
    mut req: Request,
    ctx: RouteContext<AppState>,
    cors_context: CorsContext,
    user: User,
) -> worker::Result<Response> {
    let request: StripeNangoReconnectRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => {
            return api_error(
                &cors_context,
                ApiError::ValidationError("Stripe connection details are required".into()),
            );
        }
    };
    let organisation_id = match active_organisation(&user) {
        Ok(organisation_id) => organisation_id,
        Err(api_error_value) => return api_error(&cors_context, api_error_value),
    };
    if let Err(api_error_value) = ensure_connection_id(
        &organisation_id,
        request.environment,
        request.stripe_connection_id,
    ) {
        return api_error(&cors_context, api_error_value);
    }
    let connection =
        match resolve_connection(&ctx, &organisation_id, request.stripe_connection_id).await {
            Ok(Some(connection)) => connection,
            Ok(None) => {
                return api_error(
                    &cors_context,
                    ApiError::NotFound("Stripe connection not found".into()),
                );
            }
            Err(api_error_value) => return api_error(&cors_context, api_error_value),
        };
    if connection.environment != request.environment
        || !matches!(
            connection.state,
            StripeConnectionState::Active | StripeConnectionState::AuthError
        )
    {
        return api_error(
            &cors_context,
            ApiError::ValidationError("Stripe connection is not ready to reconnect".into()),
        );
    }
    let Some(nango_connection_id) = connection.nango_connection_id else {
        return api_error(
            &cors_context,
            ApiError::ValidationError("Stripe authorization is still being prepared".into()),
        );
    };
    let Some(provider) = connection.provider_config_key.clone() else {
        return api_error(
            &cors_context,
            ApiError::ValidationError("Stripe authorization integration is missing".into()),
        );
    };
    let nango = WorkerNangoClient::with_base_url(
        ctx.data.config.nango.secret_key.clone(),
        ctx.data.config.nango.api_base_url.clone(),
    );
    let session = match nango
        .create_reconnect_session(&NangoReconnectSessionRequest {
            connection_id: nango_connection_id,
            integration_id: provider.clone(),
        })
        .await
    {
        Ok(session) => session,
        Err(nango_error) => {
            warn!(
                stripe_connection_id = %request.stripe_connection_id,
                error = %nango_error,
                "Could not create Stripe reauthorization session"
            );
            return api_error(
                &cors_context,
                ApiError::InternalServerError("Stripe reauthorization could not be started".into()),
            );
        }
    };
    json_response(
        &cors_context,
        &serde_json::json!({
            "token": session.token,
            "provider": provider,
            "stripe_connection_id": request.stripe_connection_id,
        }),
    )
}

pub async fn handle_nango_abort(
    mut req: Request,
    ctx: RouteContext<AppState>,
    cors_context: CorsContext,
    user: User,
) -> worker::Result<Response> {
    let request: StripeNangoAbortRequest = match req.json().await {
        Ok(request) => request,
        Err(_) => {
            return api_error(
                &cors_context,
                ApiError::ValidationError("Stripe connection details are required".into()),
            );
        }
    };
    let organisation_id = match active_organisation(&user) {
        Ok(organisation_id) => organisation_id,
        Err(api_error_value) => return api_error(&cors_context, api_error_value),
    };
    if let Err(api_error_value) = ensure_connection_id(
        &organisation_id,
        request.environment,
        request.stripe_connection_id,
    ) {
        return api_error(&cors_context, api_error_value);
    }
    let connection =
        match resolve_connection(&ctx, &organisation_id, request.stripe_connection_id).await {
            Ok(connection) => connection,
            Err(api_error_value) => return api_error(&cors_context, api_error_value),
        };
    if !connection.is_some_and(|connection| {
        connection.environment == request.environment
            && connection.state == StripeConnectionState::Pending
    }) {
        return Ok(cors_context.add_to_response(Response::empty()?.with_status(204)));
    }
    let command = StripeConnectionCommand::FailStripeConnection {
        organisation_id: organisation_id.clone(),
        stripe_connection_id: request.stripe_connection_id,
        error_code: request.reason.error_code().to_string(),
    };
    if let Some(response) = dispatch_command(
        &ctx,
        &User::internal("stripe-authorization"),
        &organisation_id,
        ApiCommand::StripeConnection(command),
    )
    .await?
    {
        return Ok(cors_context.add_to_response(response));
    }
    Ok(cors_context.add_to_response(Response::empty()?.with_status(204)))
}

pub async fn handle_nango_webhook(
    mut req: Request,
    ctx: RouteContext<AppState>,
) -> worker::Result<Response> {
    let body = req.text().await.unwrap_or_default();
    let signature = req.headers().get(NANGO_SIGNATURE_HEADER).ok().flatten();
    if !verify_hmac_sha256(
        &ctx.data.config.nango.webhook_secret,
        &body,
        signature.as_deref(),
    ) {
        warn!("Rejected Nango webhook with an invalid signature");
        return Response::error("invalid signature", 401);
    }
    let payload: NangoWebhook = match serde_json::from_str(&body) {
        Ok(payload) => payload,
        Err(error_value) => {
            warn!(error = %error_value, "Rejected invalid Nango webhook payload");
            return Response::error("invalid payload", 400);
        }
    };
    if payload.event_type.as_deref() != Some("auth") {
        return Response::ok("ignored");
    }
    let Some(webhook_context) = webhook_context(&payload) else {
        warn!("Ignored Nango auth webhook without valid Stripe connection tags");
        return Response::ok("ignored");
    };
    let existing = match resolve_connection(
        &ctx,
        &webhook_context.organisation_id,
        webhook_context.stripe_connection_id,
    )
    .await
    {
        Ok(Some(connection)) => connection,
        Ok(None) => {
            warn!("Stripe connection projection is not ready for the Nango callback");
            return Response::error("connection not ready", 500);
        }
        Err(api_error_value) => {
            error!(error = %api_error_value, "Could not resolve Stripe connection callback");
            return Response::error("connection lookup failed", 500);
        }
    };
    if existing.environment != webhook_context.environment {
        warn!("Ignored Nango auth webhook with a mismatched Stripe environment");
        return Response::ok("ignored");
    }
    let expected_provider = existing.provider_config_key.as_deref().unwrap_or_else(|| {
        ctx.data
            .config
            .nango
            .integration_id(webhook_context.environment)
    });
    if webhook_context.provider_config_key != expected_provider {
        warn!("Ignored Nango auth webhook with a mismatched integration");
        return Response::ok("ignored");
    }

    if !payload.success.unwrap_or(false) {
        let error_code = if payload.operation.as_deref() == Some("refresh") {
            "oauth_refresh_failed"
        } else {
            "oauth_failed"
        };
        return dispatch_webhook_failure(&ctx, &webhook_context, error_code).await;
    }
    if !matches!(payload.operation.as_deref(), Some("creation" | "override")) {
        return Response::ok("ignored");
    }

    let nango = WorkerNangoClient::with_base_url(
        ctx.data.config.nango.secret_key.clone(),
        ctx.data.config.nango.api_base_url.clone(),
    );
    let account_value: serde_json::Value = match nango
        .proxy_get(
            &webhook_context.provider_config_key,
            &webhook_context.nango_connection_id,
            STRIPE_ACCOUNT_PATH,
        )
        .await
    {
        Ok(account) => account,
        Err(nango_error) if nango_error.is_retryable() => {
            warn!(error = %nango_error, "Stripe account verification will be retried");
            return Response::error("account verification unavailable", 500);
        }
        Err(nango_error) => {
            warn!(error = %nango_error, "Stripe account authorization could not be verified");
            return dispatch_webhook_failure(&ctx, &webhook_context, "account_verification_failed")
                .await;
        }
    };
    let account = match serde_json::from_value::<StripeAccount>(account_value) {
        Ok(account) if account.id.starts_with("acct_") && account.id.len() > 5 => account,
        Ok(_) | Err(_) => {
            warn!("Stripe account verification returned an invalid account");
            return dispatch_webhook_failure(&ctx, &webhook_context, "account_verification_failed")
                .await;
        }
    };
    if existing
        .stripe_account_id
        .as_deref()
        .is_some_and(|account_id| account_id != account.id)
    {
        warn!("Rejected Stripe reauthorization for a different account");
        return dispatch_webhook_failure(&ctx, &webhook_context, "stripe_account_mismatch").await;
    }
    let should_start_catalog_sync = existing.state != StripeConnectionState::Active
        || existing.nango_connection_id.as_deref()
            != Some(webhook_context.nango_connection_id.as_str());

    let command = StripeConnectionCommand::ActivateStripeConnection {
        organisation_id: webhook_context.organisation_id.clone(),
        stripe_connection_id: webhook_context.stripe_connection_id,
        environment: webhook_context.environment,
        provider_config_key: webhook_context.provider_config_key.clone(),
        nango_connection_id: webhook_context.nango_connection_id,
        stripe_account_id: account.id.clone(),
        display_name: account.display_name(),
    };
    match dispatch_command(
        &ctx,
        &User::internal("nango"),
        &webhook_context.organisation_id,
        ApiCommand::StripeConnection(command),
    )
    .await?
    {
        None => {
            if should_start_catalog_sync
                && let Some(response) = dispatch_command(
                    &ctx,
                    &User::internal("nango"),
                    &webhook_context.organisation_id,
                    ApiCommand::StripeCatalog(StripeCatalogCommand::RequestStripeCatalogSync {
                        organisation_id: webhook_context.organisation_id.clone(),
                        stripe_connection_id: webhook_context.stripe_connection_id,
                    }),
                )
                .await?
            {
                error!(
                    status = response.status_code(),
                    "Initial Stripe catalog synchronization was not accepted"
                );
                return Response::error("catalog synchronization was not started", 500);
            }
            info!(
                stripe_connection_id = %webhook_context.stripe_connection_id,
                "Stripe account authorization activated"
            );
            Response::ok("ok")
        }
        Some(response) => {
            let status = response.status_code();
            error!(status, "Stripe connection activation command failed");
            Response::error("activation failed", 500)
        }
    }
}

fn active_organisation(user: &User) -> Result<String, ApiError> {
    let organisation_id = user
        .organisation_id
        .clone()
        .ok_or_else(|| ApiError::Forbidden("No active organisation".into()))?;
    ensure_org_matches(user, &organisation_id)?;
    Ok(organisation_id)
}

fn ensure_connection_id(
    organisation_id: &str,
    environment: StripeEnvironment,
    stripe_connection_id: Uuid,
) -> Result<(), ApiError> {
    if stripe_connection_aggregate_id(organisation_id, environment) != stripe_connection_id {
        return Err(ApiError::Forbidden(
            "Stripe connection does not belong to this organisation and environment".into(),
        ));
    }
    Ok(())
}

fn nango_connection_defaults(
    integration_id: &str,
    app_domain: Option<&str>,
    webhook_url: Option<&str>,
) -> BTreeMap<String, NangoIntegrationConfigDefaults> {
    let mut connection_config = BTreeMap::new();
    if let Some(app_domain) = app_domain {
        connection_config.insert("appDomain".to_string(), app_domain.to_string());
    }
    if let Some(webhook_url) = webhook_url {
        connection_config.insert("webhook_url".to_string(), webhook_url.to_string());
    }
    if connection_config.is_empty() {
        return BTreeMap::new();
    }
    BTreeMap::from([(
        integration_id.to_string(),
        NangoIntegrationConfigDefaults { connection_config },
    )])
}

fn webhook_context(payload: &NangoWebhook) -> Option<WebhookContext> {
    let tags = payload.tags.as_ref()?;
    let organisation_id = tags.organization_id.as_ref()?.trim().to_string();
    let stripe_connection_id = tags.stripe_connection_id?;
    let environment = tags.stripe_environment?;
    let provider_config_key = payload.provider_config_key.as_ref()?.trim().to_string();
    let nango_connection_id = payload.connection_id.as_ref()?.trim().to_string();
    if organisation_id.is_empty()
        || nango_connection_id.is_empty()
        || provider_config_key.is_empty()
        || provider_config_key.len() > 128
        || !provider_config_key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        || stripe_connection_aggregate_id(&organisation_id, environment) != stripe_connection_id
    {
        return None;
    }
    Some(WebhookContext {
        organisation_id,
        stripe_connection_id,
        environment,
        provider_config_key,
        nango_connection_id,
    })
}

async fn resolve_connection(
    ctx: &RouteContext<AppState>,
    organisation_id: &str,
    stripe_connection_id: Uuid,
) -> Result<Option<StripeConnectionIntegrationReadModel>, ApiError> {
    let query = ApiQuery::StripeConnection(
        StripeConnectionQuery::ResolveStripeConnectionForIntegration {
            organisation_id: organisation_id.to_string(),
            stripe_connection_id,
        },
    );
    let mut response = ctx
        .data
        .do_client
        .send_query_with_body(
            DoNamespace::Org,
            organisation_id,
            query,
            &User::internal("stripe-integration"),
            "/api/query",
        )
        .await
        .map_err(|error_value| {
            ApiError::InternalServerError(format!("Stripe connection lookup failed: {error_value}"))
        })?;
    let status = response.status_code();
    if !(200..300).contains(&status) {
        return Err(ApiError::InternalServerError(format!(
            "Stripe connection lookup returned {status}"
        )));
    }
    response.json().await.map_err(|error_value| {
        ApiError::InternalServerError(format!(
            "Stripe connection lookup response is invalid: {error_value}"
        ))
    })
}

async fn dispatch_webhook_failure(
    ctx: &RouteContext<AppState>,
    webhook_context: &WebhookContext,
    error_code: &str,
) -> worker::Result<Response> {
    let command = StripeConnectionCommand::FailStripeConnection {
        organisation_id: webhook_context.organisation_id.clone(),
        stripe_connection_id: webhook_context.stripe_connection_id,
        error_code: error_code.to_string(),
    };
    match dispatch_command(
        ctx,
        &User::internal("nango"),
        &webhook_context.organisation_id,
        ApiCommand::StripeConnection(command),
    )
    .await?
    {
        None => Response::ok("ok"),
        Some(response) => {
            let status = response.status_code();
            error!(status, "Stripe connection failure command was not accepted");
            Response::error("failure state was not recorded", 500)
        }
    }
}

async fn mark_connection_failed(
    ctx: &RouteContext<AppState>,
    organisation_id: &str,
    stripe_connection_id: Uuid,
    error_code: &str,
) {
    let command = StripeConnectionCommand::FailStripeConnection {
        organisation_id: organisation_id.to_string(),
        stripe_connection_id,
        error_code: error_code.to_string(),
    };
    if let Ok(Some(response)) = dispatch_command(
        ctx,
        &User::internal("nango"),
        organisation_id,
        ApiCommand::StripeConnection(command),
    )
    .await
    {
        warn!(
            status = response.status_code(),
            "Could not record Stripe authorization failure"
        );
    }
}

async fn dispatch_command(
    ctx: &RouteContext<AppState>,
    user: &User,
    organisation_id: &str,
    command: ApiCommand,
) -> worker::Result<Option<Response>> {
    let mut response = ctx
        .data
        .do_client
        .send_command(
            DoNamespace::Org,
            organisation_id,
            command,
            user,
            "/api/command",
        )
        .await
        .map_err(|error_value| format!("Stripe connection command failed: {error_value}"))?;
    let status = response.status_code();
    if (200..300).contains(&status) {
        return Ok(None);
    }
    let body = response.text().await.unwrap_or_default();
    let mut result = if body.is_empty() {
        Response::empty()?
    } else {
        Response::ok(body)?
    }
    .with_status(status);
    result
        .headers_mut()
        .set("Content-Type", "application/json")?;
    Ok(Some(result))
}

fn json_response(
    cors_context: &CorsContext,
    value: &serde_json::Value,
) -> worker::Result<Response> {
    let mut response = Response::ok(value.to_string())?;
    response
        .headers_mut()
        .set("Content-Type", "application/json")?;
    Ok(cors_context.add_to_response(response))
}

fn api_error(cors_context: &CorsContext, error_value: ApiError) -> worker::Result<Response> {
    Ok(cors_context.add_to_response(Response::from(error_value)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connect_tags_bind_the_callback_to_organisation_and_environment() {
        let organisation_id = "org_123";
        let environment = StripeEnvironment::Sandbox;
        let stripe_connection_id = stripe_connection_aggregate_id(organisation_id, environment);
        let payload = NangoWebhook {
            event_type: Some("auth".into()),
            operation: Some("creation".into()),
            success: Some(true),
            connection_id: Some("nango-generated".into()),
            provider_config_key: Some("stripe-app-sandbox".into()),
            tags: Some(NangoTags {
                organization_id: Some(organisation_id.into()),
                stripe_connection_id: Some(stripe_connection_id),
                stripe_environment: Some(environment),
            }),
        };

        let context = webhook_context(&payload).expect("webhook context");
        assert_eq!(context.organisation_id, organisation_id);
        assert_eq!(context.stripe_connection_id, stripe_connection_id);
        assert_eq!(context.nango_connection_id, "nango-generated");
    }

    #[test]
    fn webhook_rejects_provider_and_environment_mismatch() {
        let organisation_id = "org_123";
        let payload = NangoWebhook {
            event_type: Some("auth".into()),
            operation: Some("creation".into()),
            success: Some(true),
            connection_id: Some("nango-generated".into()),
            provider_config_key: Some("invalid provider".into()),
            tags: Some(NangoTags {
                organization_id: Some(organisation_id.into()),
                stripe_connection_id: Some(stripe_connection_aggregate_id(
                    organisation_id,
                    StripeEnvironment::Sandbox,
                )),
                stripe_environment: Some(StripeEnvironment::Sandbox),
            }),
        };

        assert!(webhook_context(&payload).is_none());
    }

    #[test]
    fn headless_session_defaults_supply_the_stripe_app_domain() {
        let defaults = nango_connection_defaults(
            "stripe-app-sandbox-external-live",
            Some("chnlink_example"),
            Some("https://app.example.com/api/v1/stripe/nango/webhook"),
        );

        assert_eq!(
            defaults
                .get("stripe-app-sandbox-external-live")
                .and_then(|config| config.connection_config.get("appDomain"))
                .map(String::as_str),
            Some("chnlink_example")
        );
        assert_eq!(
            defaults
                .get("stripe-app-sandbox-external-live")
                .and_then(|config| config.connection_config.get("webhook_url"))
                .map(String::as_str),
            Some("https://app.example.com/api/v1/stripe/nango/webhook")
        );
        assert!(nango_connection_defaults("stripe-app", None, None).is_empty());
    }

    #[test]
    fn stripe_account_display_name_uses_business_name_then_dashboard_then_id() {
        let account: StripeAccount = serde_json::from_value(serde_json::json!({
            "id": "acct_123",
            "business_profile": {"name": "Acme"},
            "settings": {"dashboard": {"display_name": "Dashboard name"}},
            "email": "owner@example.com"
        }))
        .expect("Stripe account");
        assert_eq!(account.display_name(), "Acme");

        let fallback: StripeAccount = serde_json::from_value(serde_json::json!({
            "id": "acct_456"
        }))
        .expect("Stripe account");
        assert_eq!(fallback.display_name(), "acct_456");
    }
}
