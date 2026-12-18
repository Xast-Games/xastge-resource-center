use axum::{Json, extract::rejection::{JsonRejection, PathRejection, QueryRejection}, http::StatusCode, response::{IntoResponse, Response}};
use const_format::formatcp;
use serde_json::json;

use crate::auth::validation::{USERNAME_MIN_LEN, USERNAME_MAX_LEN, PASSWORD_MAX_LEN, PASSWORD_MIN_LEN};

pub enum AppError {
    Unauthorized(String),               // 401
    Forbidden(String),                  // 403
    NotFound(String),                   // 404
    Conflict(String),                   // 409
    Validation(String),                 // 422
    Rejection(StatusCode, String),  
    ServiceUnavailable(anyhow::Error),  // 503, try again later
    Internal(anyhow::Error),            // 500, internal server error
}

impl AppError {
    pub const INTERNAL_SERVER_ERROR_MSG: &'static str = "Internal server error";
    pub const SERVICE_UNAVAILABLE_MSG: &'static str = "Try again later";
    pub const INVALID_TOKEN_MSG: &'static str = "Token expired or invalid";
    pub const INVALID_USERNAME_MSG: &'static str = formatcp!("Username must not contain @ and must be between {USERNAME_MIN_LEN} and {USERNAME_MAX_LEN}");
    pub const INVALID_EMAIL_MSG: &'static str = "Email is invalid";
    pub const INVALID_PASSWORD_MSG: &'static str = formatcp!("Password must contain A-Z, a-z, 0-9 and be between {PASSWORD_MIN_LEN} and {PASSWORD_MAX_LEN}");
    pub const INVALID_CREDENTIALS_MSG: &'static str = "Invalid username, email or password";
}

impl From<JsonRejection> for AppError {
    fn from(r: JsonRejection) -> Self {
        AppError::Rejection(r.status(), r.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(r: PathRejection) -> Self {
        AppError::Rejection(r.status(), r.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(r: QueryRejection) -> Self {
        AppError::Rejection(r.status(), r.body_text())
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Internal(e)
    }
}

impl From<sqlx::Error> for AppError {
    fn from(r: sqlx::Error) -> Self {
        use sqlx::Error::*;
        use sqlx::error::ErrorKind;

        match r {
            Database(db) => {
                let constraint = db.constraint()
                    .unwrap_or("unknown")
                    .to_owned();

                match db.kind() {
                    ErrorKind::UniqueViolation => 
                        AppError::Conflict(format!("{constraint}: already exists")),
                    
                    ErrorKind::ForeignKeyViolation => 
                        AppError::Conflict(format!("{constraint}: referenced row missing")),
                    
                    ErrorKind::CheckViolation | ErrorKind::NotNullViolation =>
                        AppError::Validation(format!("{constraint}: invalid value")),
            
                    _ => AppError::Internal(sqlx::Error::Database(db).into()),
                }
            },

            PoolTimedOut => 
                AppError::ServiceUnavailable(r.into()),
            
            other => 
                AppError::Internal(other.into())
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            AppError::NotFound(msg) => 
                (StatusCode::NOT_FOUND, "not_found", msg),

            AppError::Validation(msg) => 
                (StatusCode::UNPROCESSABLE_ENTITY, "validation", msg),
            
            AppError::Forbidden(msg) =>
                (StatusCode::FORBIDDEN, "forbidden", msg),

            AppError::Unauthorized(msg) =>
                (StatusCode::UNAUTHORIZED, "unauthorized", msg),

            AppError::Rejection(status, msg) => 
                (status, "bad_request", msg),
            
            AppError::Conflict(msg) =>
                (StatusCode::CONFLICT, "conflict", msg),

            AppError::ServiceUnavailable(err) => {
                tracing::warn!(error = %err, "service unavailable");
                (StatusCode::SERVICE_UNAVAILABLE, "unavailable", AppError::SERVICE_UNAVAILABLE_MSG.into())
            }

            AppError::Internal(err) => {
                tracing::error!(error = ?err, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal", AppError::INTERNAL_SERVER_ERROR_MSG.into())
            },
        };
        (status, Json(json!({ "error": code, "message": message }))).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;