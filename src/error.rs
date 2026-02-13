use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;
use tracing::error;

use crate::common::response::ApiResponse;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    InvalidInput(String),
    #[error("{0}")]
    ConfigMissing(String),
    #[error("internal server error")]
    Internal,
}

impl AppError {
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::InvalidInput(message.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::InvalidInput(message) => (StatusCode::BAD_REQUEST, 40001, message),
            Self::ConfigMissing(message) => (StatusCode::INTERNAL_SERVER_ERROR, 50001, message),
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                50000,
                "internal server error".to_string(),
            ),
        };

        if status.is_server_error() {
            error!(code, %message, "request failed");
        }

        (status, Json(ApiResponse::fail(code, &message))).into_response()
    }
}
