use std::time::{SystemTime, UNIX_EPOCH};

use argon2::{
    Argon2, password_hash::{Error::PasswordInvalid, PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{
    extract::FromRequestParts, 
    http::{
        request::Parts,
        header,
    }
};

use crate::{
    app::AppState, error::AppError, token::{TokenError, fingerprint, unix_now, verify_access},
};

pub fn validate_email(email: &str) -> bool {
    email.parse::<lettre::Address>().is_ok()
}

pub const USERNAME_MIN_LEN: usize = 3;
pub const USERNAME_MAX_LEN: usize = 32;

/// Username must not contain @ and 
/// must be between USERNAME_MIN_LEN and USERNAME_MAX_LEN
pub fn validate_username(username: &str) -> bool {
    (USERNAME_MIN_LEN..=USERNAME_MAX_LEN)
        .contains(&username.len())

    && username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub const PASSWORD_MIN_LEN: usize = 8;
pub const PASSWORD_MAX_LEN: usize = 128;

/// Password must be contain: A-Z, a-z and 0-9
/// and be between PASSWORD_MIN_LEN and PASSWORD_MAX_LEN
pub fn validate_password(password: &str) -> bool {
    (PASSWORD_MIN_LEN..=PASSWORD_MAX_LEN)
        .contains(&password.len())

    && password.chars().any(char::is_numeric)
    && password.chars().any(char::is_uppercase)
    && password.chars().any(char::is_lowercase)
}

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

pub const ACCESS_TTL_SECS: i64 = 20; // 15 mins

pub async fn hash_password(password: String) -> anyhow::Result<String> {
    let hashed = tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|h| h.to_string())
    }).await??;

    Ok(hashed)
}

pub async fn verify_password(
    password: String,
    stored_hash: String,
) -> anyhow::Result<bool> {
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&stored_hash)?;

        match Argon2::default().verify_password(password.as_bytes(), &parsed) {
            Ok(_) =>
                Ok(true),

            Err(PasswordInvalid) =>
                Ok(false),

            Err(e) =>
                Err(e.into()),
        }
    }).await?
}