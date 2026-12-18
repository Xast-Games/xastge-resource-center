use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};

use crate::{app::AppState, error::AppError};

use super::token::{TokenError, fingerprint, unix_now, verify_access};

pub struct AuthenticatedUser {
    pub id: i64,
}

impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts.headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or_else(|| AppError::Unauthorized("Missing bearer token".into()))?;

        let claims = verify_access(token, &state.jwt_secret, unix_now()).map_err(|err| {
            match err {
                TokenError::Expired =>
                    tracing::debug!(token = %fingerprint(token), "Access token expired"),

                TokenError::Malformed =>
                    tracing::debug!(token = %fingerprint(token), "Malformed access token"),

                TokenError::BadSignature =>
                    tracing::warn!(token = %fingerprint(token), "Access token with bad signature"),
            }

            AppError::Unauthorized(AppError::INVALID_TOKEN_MSG.into())
        })?;

        Ok(AuthenticatedUser { id: claims.sub })
    }
}
