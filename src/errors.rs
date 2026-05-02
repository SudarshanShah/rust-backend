use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

// Error
// 1. Your app-wide error type
#[derive(Debug)]
pub enum AppError {
    NotFound(String),
    BadRequest(String),
    InternalServerError(String),
    Unauthorized(String),
}

// 2. The error response shape
#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    message: String,
}

// 3. Teach Axum how to turn your error into an HTTP response
//    This is your @ControllerAdvice equivalent
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_label, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, "NOT_FOUND", msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "BAD_REQUEST", msg),
            AppError::InternalServerError(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_SERVER_ERROR",
                msg,
            ),
            AppError::Unauthorized(msg) =>
                (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", msg),
        };

        let body = Json(ErrorResponse {
            error: error_label.to_string(),
            message,
        });

        (status, body).into_response()
    }
}
