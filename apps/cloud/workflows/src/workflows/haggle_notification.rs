use std::fmt;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use js_sys::{Array, Uint8Array};
use lets_haggle_cloud_core::jobs::{
    CustomerSessionResumeJob, NotificationQueueMessage, OwnerSessionNotificationJob,
};
use lets_haggle_cloud_core::{ApiCommand, HaggleSessionCommand};
use lets_haggle_workers_shared::{
    User,
    clients::{DoNamespace, DurableObjectCQRSClient},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AesGcmParams, CryptoKey, WorkerGlobalScope};
use worker::{Env, Fetch, Headers, Method, Request, RequestInit};

use super::config::NotificationConfig;

#[derive(Debug)]
pub enum NotificationError {
    Retryable(String),
    Terminal {
        message: String,
        reason_code: String,
    },
}

impl NotificationError {
    pub fn reason_code(&self) -> Option<&str> {
        match self {
            Self::Retryable(_) => None,
            Self::Terminal { reason_code, .. } => Some(reason_code),
        }
    }

    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::Retryable(_))
    }
}

impl fmt::Display for NotificationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retryable(message) | Self::Terminal { message, .. } => {
                write!(formatter, "{message}")
            }
        }
    }
}

#[derive(Debug)]
struct EmailMessage {
    to: String,
    subject: String,
    html: String,
    text: String,
}

#[derive(Debug, Deserialize)]
struct ClerkUser {
    primary_email_address_id: Option<String>,
    email_addresses: Vec<ClerkEmailAddress>,
}

#[derive(Debug, Deserialize)]
struct ClerkEmailAddress {
    id: String,
    email_address: String,
    verification: Option<ClerkVerification>,
}

#[derive(Debug, Deserialize)]
struct ClerkVerification {
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CloudflareEmailResponse {
    success: bool,
}

#[derive(Debug, Serialize)]
struct CloudflareEmailRequest<'a> {
    to: &'a str,
    from: &'a str,
    subject: &'a str,
    html: &'a str,
    text: &'a str,
}

pub async fn consume(
    env: &Env,
    config: &NotificationConfig,
    message: &NotificationQueueMessage,
) -> Result<(), NotificationError> {
    let delivery = match message {
        NotificationQueueMessage::CustomerSessionResume(job) => deliver_customer(config, job).await,
        NotificationQueueMessage::OwnerSessionNotification(job) => deliver_owner(config, job).await,
    };
    match delivery {
        Ok(()) => record_delivery(env, message, true, None).await,
        Err(error) if error.is_retryable() => Err(error),
        Err(error) => {
            let reason = error.reason_code().map(str::to_string);
            record_delivery(env, message, false, reason.as_deref()).await?;
            Err(error)
        }
    }
}

async fn deliver_customer(
    config: &NotificationConfig,
    job: &CustomerSessionResumeJob,
) -> Result<(), NotificationError> {
    let email = decrypt(
        &config.contact_encryption_secret,
        &job.customer_contact_email_ciphertext,
    )
    .await?;
    let resume_secret = decrypt(
        &config.contact_encryption_secret,
        &job.customer_resume_secret_ciphertext,
    )
    .await?;
    let link = format!(
        "{}/resume/{}?token={}",
        config.customer_url.trim_end_matches('/'),
        job.session_id,
        resume_secret
    );
    let offer = clean_subject(&job.offer_name);
    let safe_offer = escape_html(&job.offer_name);
    let safe_link = escape_html(&link);
    let safe_contact = escape_html(&job.customer_contact_display);
    let message = EmailMessage {
        to: email,
        subject: format!("Return to your {offer} haggle"),
        html: format!(
            "<!doctype html><html><body style=\"font-family:ui-monospace,SFMono-Regular,Menlo,monospace;color:#24231f;background:#f1ece2;padding:24px\"><main style=\"max-width:560px;margin:auto;background:#fbf8f1;border:1px solid #d9d0c1;padding:28px\"><h1 style=\"font-size:24px\">Your secure return link</h1><p>Your negotiation for <strong>{safe_offer}</strong> is ready. The contact address shown in the haggle is {safe_contact} and is customer supplied, not verified.</p><p><a href=\"{safe_link}\" style=\"display:inline-block;background:#315f73;color:#fff;padding:12px 16px;text-decoration:none\">Return to negotiation</a></p><p style=\"color:#666158;font-size:13px\">The link is a one-time bearer credential. Opening it shows a confirmation page before it is consumed.</p></main></body></html>"
        ),
        text: format!(
            "Your secure return link\n\nYour negotiation for {} is ready. The contact address {} is customer supplied, not verified.\n\nReturn to negotiation: {}\n\nThe link is consumed only after you confirm.",
            job.offer_name, job.customer_contact_display, link
        ),
    };
    send_email(config, &message, &job.idempotency_key).await
}

async fn deliver_owner(
    config: &NotificationConfig,
    job: &OwnerSessionNotificationJob,
) -> Result<(), NotificationError> {
    let email = owner_email(config, &job.owner_user_id).await?;
    let link = format!(
        "{}/haggles/{}",
        config.owner_url.trim_end_matches('/'),
        job.session_id
    );
    let amount = format_amount(job.total, &job.currency);
    let safe_offer = escape_html(&job.offer_name);
    let safe_contact = escape_html(&job.customer_contact_display);
    let safe_amount = escape_html(&amount);
    let safe_link = escape_html(&link);
    let message = EmailMessage {
        to: email,
        subject: format!("New haggle for {}", clean_subject(&job.offer_name)),
        html: format!(
            "<!doctype html><html><body style=\"font-family:ui-monospace,SFMono-Regular,Menlo,monospace;color:#24231f;background:#f1ece2;padding:24px\"><main style=\"max-width:560px;margin:auto;background:#fbf8f1;border:1px solid #d9d0c1;padding:28px\"><h1 style=\"font-size:24px\">A proposal is waiting</h1><p><strong>{safe_offer}</strong> has an active proposal at {safe_amount}.</p><p>Customer supplied contact: {safe_contact}. This address is not verified.</p><p><a href=\"{safe_link}\" style=\"display:inline-block;background:#315f73;color:#fff;padding:12px 16px;text-decoration:none\">Open owner negotiation</a></p><p style=\"color:#666158;font-size:13px\">Clerk sign-in and exact offer ownership are required after opening the link.</p></main></body></html>"
        ),
        text: format!(
            "A proposal is waiting\n\n{} has an active proposal at {}.\nCustomer supplied contact: {}. This address is not verified.\n\nOpen owner negotiation: {}\n\nClerk sign-in and exact offer ownership are required.",
            job.offer_name, amount, job.customer_contact_display, link
        ),
    };
    send_email(config, &message, &job.idempotency_key).await
}

async fn owner_email(
    config: &NotificationConfig,
    owner_user_id: &str,
) -> Result<String, NotificationError> {
    if owner_user_id.is_empty()
        || owner_user_id.len() > 128
        || !owner_user_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err(terminal(
            "Owner identity is not valid",
            "owner_destination_unavailable",
        ));
    }
    let headers = Headers::new();
    headers
        .set(
            "Authorization",
            &format!("Bearer {}", config.clerk_secret_key),
        )
        .map_err(|error| retryable(format!("Could not prepare Clerk request: {error}")))?;
    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(headers);
    let request = Request::new_with_init(
        &format!(
            "{}/v1/users/{owner_user_id}",
            config.clerk_api_base_url.trim_end_matches('/')
        ),
        &init,
    )
    .map_err(|error| retryable(format!("Could not build Clerk request: {error}")))?;
    let mut response = Fetch::Request(request)
        .send()
        .await
        .map_err(|error| retryable(format!("Clerk user lookup could not complete: {error}")))?;
    let status = response.status_code();
    let bytes = response.bytes().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(if status == 429 || status >= 500 {
            retryable(format!("Clerk user lookup returned {status}"))
        } else {
            terminal(
                format!("Clerk user lookup returned {status}"),
                "owner_destination_unavailable",
            )
        });
    }
    let user: ClerkUser = serde_json::from_slice(&bytes)
        .map_err(|error| retryable(format!("Clerk user response could not be decoded: {error}")))?;
    let verified = |address: &&ClerkEmailAddress| {
        address
            .verification
            .as_ref()
            .and_then(|verification| verification.status.as_deref())
            == Some("verified")
    };
    user.email_addresses
        .iter()
        .filter(verified)
        .find(|address| Some(address.id.as_str()) == user.primary_email_address_id.as_deref())
        .or_else(|| user.email_addresses.iter().find(verified))
        .map(|address| address.email_address.clone())
        .ok_or_else(|| {
            terminal(
                "Owner has no verified email destination",
                "owner_destination_unavailable",
            )
        })
}

async fn send_email(
    config: &NotificationConfig,
    message: &EmailMessage,
    idempotency_key: &str,
) -> Result<(), NotificationError> {
    if config.email_from.contains(['\r', '\n']) {
        return Err(terminal(
            "Notification sender is not valid",
            "notification_configuration_unavailable",
        ));
    }
    let headers = Headers::new();
    headers
        .set(
            "Authorization",
            &format!("Bearer {}", config.cloudflare_email_api_token),
        )
        .map_err(|error| retryable(format!("Could not prepare email request: {error}")))?;
    headers
        .set("Content-Type", "application/json")
        .map_err(|error| retryable(format!("Could not prepare email request: {error}")))?;
    headers
        .set("Idempotency-Key", idempotency_key)
        .map_err(|error| retryable(format!("Could not prepare email request: {error}")))?;
    let body = serde_json::to_string(&CloudflareEmailRequest {
        to: &message.to,
        from: &config.email_from,
        subject: &message.subject,
        html: &message.html,
        text: &message.text,
    })
    .map_err(|error| retryable(format!("Could not encode email request: {error}")))?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(Some(body.into()));
    let request = Request::new_with_init(
        &format!(
            "{}/{}/email/sending/send",
            config.email_api_base_url.trim_end_matches('/'),
            config.cloudflare_account_id,
        ),
        &init,
    )
    .map_err(|error| retryable(format!("Could not build email request: {error}")))?;
    let mut response = Fetch::Request(request).send().await.map_err(|error| {
        retryable(format!(
            "Email delivery request could not complete: {error}"
        ))
    })?;
    let status = response.status_code();
    let bytes = response.bytes().await.unwrap_or_default();
    if (200..300).contains(&status) {
        let accepted = serde_json::from_slice::<CloudflareEmailResponse>(&bytes)
            .map(|response| response.success)
            .unwrap_or(false);
        if accepted {
            return Ok(());
        }
        return Err(retryable("Email provider did not accept the message"));
    }
    Err(if status == 429 || status >= 500 {
        retryable(format!("Email provider returned {status}"))
    } else {
        terminal(
            format!("Email provider returned {status}"),
            "notification_destination_unavailable",
        )
    })
}

async fn record_delivery(
    env: &Env,
    message: &NotificationQueueMessage,
    accepted: bool,
    reason_code: Option<&str>,
) -> Result<(), NotificationError> {
    let (session_id, organisation_id, message_id, notification_kind) = match message {
        NotificationQueueMessage::CustomerSessionResume(job) => (
            &job.session_id,
            &job.organisation_id,
            &job.message_id,
            "customer",
        ),
        NotificationQueueMessage::OwnerSessionNotification(job) => (
            &job.session_id,
            &job.organisation_id,
            &job.message_id,
            "owner",
        ),
    };
    let organisation_namespace = env
        .durable_object("ORGANISATION")
        .map_err(|error| retryable(format!("Organisation binding is unavailable: {error}")))?;
    let session_namespace = env
        .durable_object("HAGGLE_SESSION")
        .map_err(|error| retryable(format!("Session binding is unavailable: {error}")))?;
    let client = DurableObjectCQRSClient::create(organisation_namespace, session_namespace);
    let command = ApiCommand::HaggleSession(HaggleSessionCommand::RecordNotificationDelivery {
        organisation_id: organisation_id.clone(),
        session_id: session_id.clone(),
        command_id: format!("notification:{message_id}"),
        message_id: message_id.clone(),
        notification_kind: notification_kind.to_string(),
        accepted,
        reason_code: reason_code.map(str::to_string),
    });
    let mut response = client
        .send_command(
            DoNamespace::Session,
            session_id,
            &command,
            &User::internal("haggle-notification"),
            "/api/command",
        )
        .await
        .map_err(|error| {
            retryable(format!(
                "Notification result could not be recorded: {error}"
            ))
        })?;
    let status = response.status_code();
    if (200..300).contains(&status) {
        return Ok(());
    }
    let detail = response.text().await.unwrap_or_default();
    Err(if status >= 500 {
        retryable(format!(
            "Session notification result returned {status}: {detail}"
        ))
    } else {
        terminal(
            format!("Session notification result returned {status}: {detail}"),
            "notification_result_rejected",
        )
    })
}

async fn decrypt(secret: &str, value: &str) -> Result<String, NotificationError> {
    let (iv, ciphertext) = parse_ciphertext(value)?;
    let digest = Sha256::digest(secret.as_bytes());
    let key_data = Uint8Array::from(digest.as_slice());
    let usages = Array::new();
    usages.push(&JsValue::from_str("decrypt"));
    let scope: WorkerGlobalScope = js_sys::global().unchecked_into();
    let subtle = scope
        .crypto()
        .map_err(|error| retryable(format!("Web Crypto is unavailable: {error:?}")))?
        .subtle();
    let imported = subtle
        .import_key_with_str(
            "raw",
            key_data.unchecked_ref(),
            "AES-GCM",
            false,
            usages.as_ref(),
        )
        .map_err(|error| retryable(format!("Contact key could not be imported: {error:?}")))?;
    let key: CryptoKey = JsFuture::from(imported)
        .await
        .map_err(|error| retryable(format!("Contact key could not be imported: {error:?}")))?
        .dyn_into()
        .map_err(|_error| retryable("Contact key has an unexpected format"))?;
    let iv = Uint8Array::from(iv.as_slice());
    let params = AesGcmParams::new_with_u8_array("AES-GCM", &iv);
    let ciphertext = Uint8Array::from(ciphertext.as_slice());
    let decrypted = subtle
        .decrypt_with_object_and_js_u8_array(params.unchecked_ref(), &key, &ciphertext)
        .map_err(|_error| {
            terminal(
                "Contact payload could not be opened",
                "contact_payload_unavailable",
            )
        })?;
    let value = JsFuture::from(decrypted).await.map_err(|_error| {
        terminal(
            "Contact payload could not be opened",
            "contact_payload_unavailable",
        )
    })?;
    String::from_utf8(Uint8Array::new(&value).to_vec())
        .map_err(|_error| terminal("Contact payload is not text", "contact_payload_unavailable"))
}

fn parse_ciphertext(value: &str) -> Result<(Vec<u8>, Vec<u8>), NotificationError> {
    let mut parts = value.split('.');
    let version = parts.next();
    let iv = parts.next();
    let ciphertext = parts.next();
    if version != Some("v1") || iv.is_none() || ciphertext.is_none() || parts.next().is_some() {
        return Err(terminal(
            "Contact payload format is not supported",
            "contact_payload_unavailable",
        ));
    }
    let iv = URL_SAFE_NO_PAD
        .decode(iv.unwrap_or_default())
        .map_err(|_error| {
            terminal(
                "Contact payload IV is not valid",
                "contact_payload_unavailable",
            )
        })?;
    let ciphertext = URL_SAFE_NO_PAD
        .decode(ciphertext.unwrap_or_default())
        .map_err(|_error| {
            terminal(
                "Contact payload is not valid",
                "contact_payload_unavailable",
            )
        })?;
    if iv.len() != 12 || ciphertext.len() < 16 {
        return Err(terminal(
            "Contact payload has an invalid length",
            "contact_payload_unavailable",
        ));
    }
    Ok((iv, ciphertext))
}

fn retryable(message: impl Into<String>) -> NotificationError {
    NotificationError::Retryable(message.into())
}

fn terminal(message: impl Into<String>, reason_code: impl Into<String>) -> NotificationError {
    NotificationError::Terminal {
        message: message.into(),
        reason_code: reason_code.into(),
    }
}

fn clean_subject(value: &str) -> String {
    value.replace(['\r', '\n'], " ").chars().take(100).collect()
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn format_amount(total: i64, currency: &str) -> String {
    format!("{} {:.2}", currency.to_uppercase(), total as f64 / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_browser_ciphertext_envelope() {
        let iv = URL_SAFE_NO_PAD.encode([0_u8; 12]);
        let payload = URL_SAFE_NO_PAD.encode([1_u8; 24]);
        let (decoded_iv, decoded_payload) =
            parse_ciphertext(&format!("v1.{iv}.{payload}")).expect("valid ciphertext envelope");
        assert_eq!(decoded_iv, vec![0; 12]);
        assert_eq!(decoded_payload, vec![1; 24]);
    }

    #[test]
    fn rejects_a_short_authentication_payload() {
        let iv = URL_SAFE_NO_PAD.encode([0_u8; 12]);
        let payload = URL_SAFE_NO_PAD.encode([1_u8; 8]);
        assert!(parse_ciphertext(&format!("v1.{iv}.{payload}")).is_err());
    }

    #[test]
    fn escapes_customer_content_for_email_html() {
        assert_eq!(escape_html("<A & B>\"'"), "&lt;A &amp; B&gt;&quot;&#39;");
    }
}
