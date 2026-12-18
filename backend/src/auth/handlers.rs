use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use crate::{
    app::{AppJson, AppState},
    error::{AppError, AppResult},
};

use super::{
    db,
    dto::{LoginDto, RefreshDto, RegisterDto, TokensDto, UserDto},
    extractor::AuthenticatedUser,
    password::{hash_password, verify_password},
    token::{hash_token, issue_tokens},
    validation::{validate_email, validate_password, validate_username},
};

pub async fn me(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> AppResult<Json<UserDto>> {
    let user = db::find_user_by_id(&pool, user.id)
        .await?
        .ok_or_else(|| AppError::Unauthorized(AppError::INVALID_TOKEN_MSG.into()))?;

    Ok(Json(user))
}

// TODO: add logout from all devices - delete all refresh tokens
// where user_id = AuthenticatedUser.id
pub async fn logout(
    State(pool): State<PgPool>,
    AppJson(body): AppJson<RefreshDto>,
) -> AppResult<StatusCode> {
    db::delete_refresh_token(&pool, &hash_token(&body.refresh_token)).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn refresh(
    State(state): State<AppState>,
    AppJson(body): AppJson<RefreshDto>,
) -> AppResult<Json<TokensDto>> {
    // Begin transaction
    let mut tx = state.db.begin().await?;

    let user_id = db::take_refresh_token(&mut *tx, &hash_token(&body.refresh_token)).await?;

    if let Some(id) = user_id {
        let tokens = issue_tokens(
            &mut *tx,
            id,
            &state.jwt_secret
        ).await?;
        tx.commit().await?;

        Ok(Json(tokens))
    } else {
        Err(AppError::Unauthorized(AppError::INVALID_TOKEN_MSG.into()))
    }
}

pub async fn register(
    State(pool): State<PgPool>,
    AppJson(body): AppJson<RegisterDto>,
) -> AppResult<(StatusCode, Json<UserDto>)> {
    // TODO: move validation to RegisterDto
    if !validate_password(&body.password) {
        return Err(AppError::Validation(AppError::INVALID_PASSWORD_MSG.into()))
    }

    let username = body.username.trim();
    if !validate_username(username) {
        return Err(AppError::Validation(AppError::INVALID_USERNAME_MSG.into()))
    }

    let email = body.email.trim().to_lowercase();
    if !validate_email(&email) {
        return Err(AppError::Validation(AppError::INVALID_EMAIL_MSG.into()))
    }

    let pswd_hash = hash_password(body.password).await?;

    let user = db::insert_user(&pool, username, &email, &pswd_hash).await?;

    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn login(
    State(state): State<AppState>,
    AppJson(body): AppJson<LoginDto>,
) -> AppResult<Json<TokensDto>> {
    let login = body.username_email.trim();

    let creds = db::find_credentials(&state.db, &login.to_lowercase(), login)
        .await?
        .ok_or_else(|| AppError::Unauthorized(AppError::INVALID_CREDENTIALS_MSG.into()))?;

    if !verify_password(body.password, creds.pswd_hash).await? {
        return Err(AppError::Unauthorized(AppError::INVALID_CREDENTIALS_MSG.into()));
    }

    let tokens = issue_tokens(
        &state.db,
        creds.id,
        &state.jwt_secret,
    ).await?;

    Ok(Json(tokens))
}
