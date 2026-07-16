use worker::Response;

use crate::organisation::exceptions::AppError;

pub enum ApiResult {
    Success(Response),
    Failed(Response),
}

impl ApiResult {
    pub fn into_response(self) -> Response {
        match self {
            ApiResult::Success(r) | ApiResult::Failed(r) => r,
        }
    }

    pub fn response(&self) -> &Response {
        match self {
            ApiResult::Success(r) | ApiResult::Failed(r) => r,
        }
    }

    pub fn is_success(&self) -> bool {
        matches!(self, ApiResult::Success(_))
    }

    pub fn from_unit_result(result: Result<(), AppError>) -> Self {
        match result {
            Ok(()) => match Response::empty() {
                Ok(response) => Self::Success(response.with_status(204)),
                Err(err) => Self::Failed(AppError::Internal(err.to_string()).into()),
            },
            Err(err) => Self::Failed(err.into()),
        }
    }

    pub fn from_json_result<T: serde::Serialize>(result: Result<T, AppError>) -> Self {
        match result {
            Ok(data) => match Response::from_json(&data) {
                Ok(response) => Self::Success(response),
                Err(err) => Self::Failed(AppError::Internal(err.to_string()).into()),
            },
            Err(err) => Self::Failed(err.into()),
        }
    }
}
