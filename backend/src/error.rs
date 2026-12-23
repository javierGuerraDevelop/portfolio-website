use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use thiserror::Error;

/// Standard success envelope returned by all public endpoints.
#[derive(Debug, Serialize)]
pub struct SuccessEnvelope<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    pub data: T,
}

impl<T> SuccessEnvelope<T> {
    /// Creates a success envelope without an optional notice message.
    pub fn new(data: T) -> Self {
        Self {
            success: true,
            message: None,
            data,
        }
    }

    /// Creates a success envelope with an optional human-readable notice message.
    pub fn with_message(data: T, message: Option<String>) -> Self {
        Self {
            success: true,
            message,
            data,
        }
    }
}

/// Standard error envelope returned by every failure response.
#[derive(Debug, Serialize)]
pub struct ErrorEnvelope {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    pub error: String,
}

impl ErrorEnvelope {
    /// Creates an error envelope containing a safe user-facing message.
    pub fn new(error: impl Into<String>) -> Self {
        Self {
            success: false,
            message: None,
            error: error.into(),
        }
    }
}

/// Domain error mapped directly to an HTTP status code and JSON error envelope.
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    TooManyRequests(String),
    #[error("{0}")]
    BadGateway(String),
    #[error("{0}")]
    Internal(String),
}

impl ApiError {
    /// Returns the HTTP status code associated with this error variant.
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::BadGateway(_) => StatusCode::BAD_GATEWAY,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ApiError {
    /// Serializes the error into the standard JSON error envelope response.
    fn into_response(self) -> Response {
        let status = self.status_code();
        let body = ErrorEnvelope::new(self.to_string());
        (status, Json(body)).into_response()
    }
}
