use std::{error::Error, fmt};

use worker::Response;

use crate::haggle_session::write_side::domain::haggle_session::HaggleSessionError;

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    Gone(String),
    Internal(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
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

impl From<HaggleSessionError> for AppError {
    fn from(error: HaggleSessionError) -> Self {
        match error {
            HaggleSessionError::NotFound | HaggleSessionError::IdentityMismatch => {
                Self::NotFound(error.to_string())
            }
            HaggleSessionError::Forbidden => Self::Forbidden(error.to_string()),
            HaggleSessionError::VersionConflict
            | HaggleSessionError::ProposalConflict
            | HaggleSessionError::CheckoutConflict(_) => Self::Conflict(error.to_string()),
            HaggleSessionError::SessionClosed | HaggleSessionError::InvalidResumeSecret => {
                Self::Gone(error.to_string())
            }
            HaggleSessionError::AlreadyExists | HaggleSessionError::InvalidProposal(_) => {
                Self::BadRequest(error.to_string())
            }
        }
    }
}

impl From<anyhow::Error> for AppError {
    fn from(error: anyhow::Error) -> Self {
        Self::Internal(format!("{error:#}"))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self::Internal(format!("Serialization error: {error}"))
    }
}

impl From<AppError> for Response {
    #[allow(clippy::unwrap_used)]
    fn from(error: AppError) -> Self {
        let (status, message) = match &error {
            AppError::BadRequest(message) => (400, message.as_str()),
            AppError::Forbidden(message) => (403, message.as_str()),
            AppError::NotFound(message) => (404, message.as_str()),
            AppError::Conflict(message) => (409, message.as_str()),
            AppError::Gone(message) => (410, message.as_str()),
            AppError::Internal(_) => (500, "The haggle could not be updated"),
        };
        Response::error(message, status).unwrap()
    }
}
