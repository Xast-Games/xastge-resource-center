use axum::{Json, extract::rejection::{JsonRejection, PathRejection, QueryRejection}, http::StatusCode, response::{IntoResponse, Response}};
use serde_json::json;

pub enum AppError {
    NotFound(String),                   // 404
    Validation(String),                 // 422
    Conflict(String),                   // 409
    Rejection(StatusCode, String),  
    ServiceUnavailable(anyhow::Error),  // 503, try again later
    Internal(anyhow::Error),            // 500, internal server error
}

impl AppError {
    pub const INTERNAL_SERVER_ERROR_MSG: &'static str = "Internal server error";
    pub const SERVICE_UNAVAILABLE_MSG: &'static str = "Try again later";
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