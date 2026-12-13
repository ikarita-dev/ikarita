//! The one error type of the API, and how each error becomes an HTTP answer.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// An error of the API.
#[derive(Debug)]
pub enum ApiError {
    Unauthorized,
    NotFound,
    Invalid(String),
}

impl From<String> for ApiError {
    fn from(message: String) -> Self {
        ApiError::Invalid(message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self {
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Invalid(_) => StatusCode::BAD_REQUEST,
        };
        status.into_response()
    }
}
