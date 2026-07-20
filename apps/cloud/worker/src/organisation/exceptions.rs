use std::{
    error::Error,
    fmt::{Display, Formatter, Result},
};

use tracing::error;

use crate::organisation::{
    authorization::DenyReason,
    write_side::domain::{
        offer::OfferDomainError, session_request::SessionRequestDomainError,
        stripe_catalog::StripeCatalogDomainError, stripe_connection::StripeConnectionDomainError,
    },
};

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    Gone(String),
    Internal(String),
}

impl Display for AppError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::BadRequest(message)
            | Self::Forbidden(message)
            | Self::NotFound(message)
            | Self::Conflict(message)
            | Self::Gone(message)
            | Self::Internal(message) => write!(formatter, "{message}"),
        }
    }
}

impl Error for AppError {}

impl From<AppError> for worker::Response {
    #[allow(clippy::unwrap_used)]
    fn from(error: AppError) -> Self {
        let (message, status) = match &error {
            AppError::BadRequest(message) => (message.as_str(), 400),
            AppError::Forbidden(message) => (message.as_str(), 403),
            AppError::NotFound(message) => (message.as_str(), 404),
            AppError::Conflict(message) => (message.as_str(), 409),
            AppError::Gone(message) => (message.as_str(), 410),
            AppError::Internal(message) => {
                error!(%message, "Internal organisation error");
                ("An internal server error occurred", 500)
            }
        };
        worker::Response::error(message, status).unwrap()
    }
}

impl From<DenyReason> for AppError {
    fn from(reason: DenyReason) -> Self {
        Self::Forbidden(reason.to_string())
    }
}

macro_rules! domain_error {
    ($error:ty, $not_found:path) => {
        impl From<$error> for AppError {
            fn from(error: $error) -> Self {
                match error {
                    $not_found => Self::NotFound(error.to_string()),
                    _ => Self::BadRequest(error.to_string()),
                }
            }
        }
    };
}

impl From<OfferDomainError> for AppError {
    fn from(error: OfferDomainError) -> Self {
        match error {
            OfferDomainError::NotFound => Self::NotFound(error.to_string()),
            OfferDomainError::VersionConflict => Self::Conflict(error.to_string()),
            OfferDomainError::AlreadyExists | OfferDomainError::InvalidCommand(_) => {
                Self::BadRequest(error.to_string())
            }
        }
    }
}
domain_error!(
    SessionRequestDomainError,
    SessionRequestDomainError::NotFound
);
domain_error!(
    StripeConnectionDomainError,
    StripeConnectionDomainError::NotFound
);
domain_error!(StripeCatalogDomainError, StripeCatalogDomainError::NotFound);

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self::Internal(format!("Serialization error: {error}"))
    }
}

impl From<anyhow::Error> for AppError {
    fn from(error: anyhow::Error) -> Self {
        Self::Internal(format!("{error:#}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_version_conflicts_map_to_http_conflicts() {
        assert!(matches!(
            AppError::from(OfferDomainError::VersionConflict),
            AppError::Conflict(_)
        ));
    }
}
