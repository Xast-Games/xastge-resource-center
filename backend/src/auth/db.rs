use sqlx::{FromRow, PgExecutor, Row, postgres::PgRow};

use super::dto::UserDto;

pub struct UserCredentials {
    pub id: i64,
    pub pswd_hash: String,
}

impl<'r> FromRow<'r, PgRow> for UserCredentials {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        Ok(UserCredentials {
            id: row.try_get("id")?,
            pswd_hash: row.try_get("pswd_hash")?,
        })
    }
}

pub async fn insert_user(
    executor: impl PgExecutor<'_>,
    username: &str,
    email: &str,
    pswd_hash: &str,
) -> sqlx::Result<UserDto> {
    sqlx::query_as::<_, UserDto>(
        "insert into users (username, email, pswd_hash)
        values ($1, $2, $3)
        returning id, username, email",
    )
        .bind(username)
        .bind(email)
        .bind(pswd_hash)
        .fetch_one(executor)
        .await
}

pub async fn find_user_by_id(
    executor: impl PgExecutor<'_>,
    id: i64,
) -> sqlx::Result<Option<UserDto>> {
    sqlx::query_as::<_, UserDto>(
        "select id, username, email from users
        where id = $1"
    )
        .bind(id)
        .fetch_optional(executor)
        .await
}

/// `email` must already be lowercased, `username` is matched as is.
pub async fn find_credentials(
    executor: impl PgExecutor<'_>,
    email: &str,
    username: &str,
) -> sqlx::Result<Option<UserCredentials>> {
    sqlx::query_as::<_, UserCredentials>(
        "select id, pswd_hash from users
        where email = $1 or username = $2"
    )
        .bind(email)
        .bind(username)
        .fetch_optional(executor)
        .await
}

pub async fn insert_refresh_token(
    executor: impl PgExecutor<'_>,
    token_hash: &[u8],
    user_id: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into refresh_tokens (token_hash, user_id, expires_at)
        values ($1, $2, now() + interval '30 days')"
    )
        .bind(token_hash)
        .bind(user_id)
        .execute(executor)
        .await?;

    Ok(())
}

/// Deletes a live refresh token and returns its owner.
/// `None` if the token does not exist or has expired.
pub async fn take_refresh_token(
    executor: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar::<_, i64>(
        "delete from refresh_tokens
        where token_hash = $1 and expires_at > now()
        returning user_id"
    )
        .bind(token_hash)
        .fetch_optional(executor)
        .await
}

pub async fn delete_refresh_token(
    executor: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> sqlx::Result<()> {
    sqlx::query(
        "delete from refresh_tokens
        where token_hash = $1"
    )
        .bind(token_hash)
        .execute(executor)
        .await?;

    Ok(())
}
