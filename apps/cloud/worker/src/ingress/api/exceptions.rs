use std::{
    error::Error,
    fmt::{Display, Formatter, Result},
};

#[derive(Debug)]
pub enum ApiError {
    NotFound(String),
    Unauthorised(String),
    Forbidden(String),
    ValidationError(String),
    InternalServerError(String),
}

impl Display for ApiError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ApiError::NotFound(msg) => write!(f, "Not found: {msg}"),
            ApiError::Unauthorised(msg) => write!(f, "Unauthorised: {msg}"),
            ApiError::Forbidden(msg) => write!(f, "Forbidden: {msg}"),
            ApiError::ValidationError(msg) => write!(f, "Validation error: {msg}"),
            ApiError::InternalServerError(msg) => write!(f, "Internal server error: {msg}"),
        }
    }
}

impl Error for ApiError {}

impl From<ApiError> for worker::Response {
    #[allow(clippy::unwrap_used)]
    fn from(error: ApiError) -> Self {
        let status = match &error {
            ApiError::NotFound(_) => 404,
            ApiError::Unauthorised(_) => 401,
            ApiError::Forbidden(_) => 403,
            ApiError::ValidationError(_) => 400,
            ApiError::InternalServerError(_) => 500,
        };
        worker::Response::error(error.to_string(), status).unwrap()
    }
}
