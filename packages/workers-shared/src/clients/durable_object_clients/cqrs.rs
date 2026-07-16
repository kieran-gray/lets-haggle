use std::error::Error as StdError;
use std::fmt;

use serde::Serialize;
use tracing::error;
use worker::{Headers, Method, ObjectNamespace, Request, RequestInit, Response, Stub};

use crate::clients::worker_clients::auth::User;

const DURABLE_OBJECT_BASE_URL: &str = "https://durable.lets-haggle.invalid";

#[allow(clippy::absolute_paths)]
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    StubError(String),
    SerializationError(String),
    RequestError(String),
    DurableObjectError(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StubError(msg) => write!(f, "Failed to get DO stub: {msg}"),
            Self::SerializationError(msg) => write!(f, "Serialization error: {msg}"),
            Self::RequestError(msg) => write!(f, "Request error: {msg}"),
            Self::DurableObjectError(msg) => write!(f, "Durable Object error: {msg}"),
        }
    }
}

impl StdError for Error {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoNamespace {
    Org,
    Session,
}

pub struct DurableObjectCQRSClient {
    org_namespace: ObjectNamespace,
    session_namespace: ObjectNamespace,
}

impl DurableObjectCQRSClient {
    pub fn create(org_namespace: ObjectNamespace, session_namespace: ObjectNamespace) -> Self {
        Self {
            org_namespace,
            session_namespace,
        }
    }

    pub async fn send_command<C: Serialize>(
        &self,
        namespace: DoNamespace,
        routing_key: &str,
        command: C,
        user: &User,
        url: &str,
    ) -> Result<Response> {
        let body = Self::serialize(&command)?;

        let headers = Self::create_headers_with_user(user)?;

        let stub = self.get_stub(namespace, routing_key)?;
        let request = Self::build_request(url, Method::Post, headers, Some(body))?;

        stub.fetch_with_request(request).await.map_err(|e| {
            error!(error = ?e, routing_key = %routing_key, "DO fetch failed");
            Error::DurableObjectError(format!("Durable Object responded with error: {e}"))
        })
    }

    pub async fn websocket_command(
        &self,
        namespace: DoNamespace,
        routing_key: &str,
        user: &User,
        url: &str,
    ) -> Result<Response> {
        let headers = Self::create_headers_with_user(user)?;
        headers
            .append("Upgrade", "websocket")
            .map_err(|e| Error::RequestError(format!("Failed to set Upgrade header: {e}")))?;

        let stub = self.get_stub(namespace, routing_key)?;
        let request = Self::build_request(url, Method::Get, headers, None)?;

        stub.fetch_with_request(request).await.map_err(|e| {
            error!(error = ?e, routing_key = %routing_key, "DO fetch failed");
            Error::DurableObjectError(format!("Durable Object responded with error: {e}"))
        })
    }

    pub async fn send_query(
        &self,
        namespace: DoNamespace,
        routing_key: &str,
        url: &str,
        user: &User,
    ) -> Result<Response> {
        let headers = Self::create_headers_with_user(user)?;
        let stub = self.get_stub(namespace, routing_key)?;
        let request = Self::build_request(url, Method::Get, headers, None)?;

        stub.fetch_with_request(request).await.map_err(|e| {
            error!(error = ?e, routing_key = %routing_key, "DO fetch failed");
            Error::DurableObjectError(format!("Durable Object responded with error: {e}"))
        })
    }

    pub async fn send_query_with_body<Q: Serialize>(
        &self,
        namespace: DoNamespace,
        routing_key: &str,
        query: Q,
        user: &User,
        url: &str,
    ) -> Result<Response> {
        let body = Self::serialize(&query)?;
        let headers = Self::create_headers_with_user(user)?;

        let stub = self.get_stub(namespace, routing_key)?;
        let request = Self::build_request(url, Method::Post, headers, Some(body))?;

        stub.fetch_with_request(request).await.map_err(|e| {
            error!(error = ?e, routing_key = %routing_key, "DO fetch failed");
            Error::DurableObjectError(format!("Durable Object responded with error: {e}"))
        })
    }

    pub async fn send_public_query_with_body<Q: Serialize>(
        &self,
        namespace: DoNamespace,
        routing_key: &str,
        query: Q,
        url: &str,
    ) -> Result<Response> {
        let body = Self::serialize(&query)?;
        let headers = Headers::new();
        headers
            .set("Content-Type", "application/json")
            .map_err(|e| Error::RequestError(format!("Failed to set Content-Type header: {e}")))?;
        let stub = self.get_stub(namespace, routing_key)?;
        let request = Self::build_request(url, Method::Post, headers, Some(body))?;

        stub.fetch_with_request(request).await.map_err(|e| {
            error!(error = ?e, routing_key = %routing_key, "DO fetch failed");
            Error::DurableObjectError(format!("Durable Object responded with error: {e}"))
        })
    }

    fn serialize<T: Serialize>(value: &T) -> Result<String> {
        serde_json::to_string(value).map_err(|e| {
            error!(error = ?e, "Failed to serialize value");
            Error::SerializationError(format!("Failed to serialize: {e}"))
        })
    }

    fn create_headers_with_user(user: &User) -> Result<Headers> {
        let headers = Headers::new();

        let user_json = serde_json::to_string(user)
            .map_err(|e| Error::SerializationError(format!("Failed to serialize user: {e}")))?;

        headers
            .set("X-User-Info", &user_json)
            .map_err(|e| Error::RequestError(format!("Failed to set X-User-Info header: {e}")))?;

        headers
            .set("Content-Type", "application/json")
            .map_err(|e| Error::RequestError(format!("Failed to set Content-Type header: {e}")))?;

        Ok(headers)
    }

    fn get_stub(&self, namespace: DoNamespace, routing_key: &str) -> Result<Stub> {
        let object_namespace = match namespace {
            DoNamespace::Org => &self.org_namespace,
            DoNamespace::Session => &self.session_namespace,
        };
        object_namespace.get_by_name(routing_key).map_err(|e| {
            error!(error = ?e, routing_key = %routing_key, "Failed to get DO stub");
            Error::StubError(format!("Could not fetch aggregate stub: {e}"))
        })
    }

    fn build_request(
        url: &str,
        method: Method,
        headers: Headers,
        body: Option<String>,
    ) -> Result<Request> {
        let mut init = RequestInit::new();
        init.with_method(method).with_headers(headers);

        if let Some(body_content) = body {
            init.with_body(Some(body_content.into()));
        }

        let full_url = format!("{DURABLE_OBJECT_BASE_URL}{url}");

        Request::new_with_init(&full_url, &init).map_err(|e| {
            error!(error = ?e, url = %full_url, "Failed to create request");
            Error::RequestError(format!("Failed to create request: {e}"))
        })
    }
}

pub type DurableObjectCQRSClientError = Error;
