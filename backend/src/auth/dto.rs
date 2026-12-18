use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Row, postgres::PgRow};

#[derive(Serialize, Deserialize)]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub email: String,
}

impl<'r> FromRow<'r, PgRow> for UserDto {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        Ok(UserDto {
            id: row.try_get("id")?,
            username: row.try_get("username")?,
            email: row.try_get("email")?,
        })
    }
}

#[derive(Serialize, Deserialize)]
pub struct RegisterDto {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct LoginDto {
    pub username_email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct TokensDto {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

#[derive(Serialize, Deserialize)]
pub struct RefreshDto {
    pub refresh_token: String,
}
