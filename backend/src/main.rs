
use axum::{
    Json, Router, extract::State, http::StatusCode, response::Html, routing::{get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::{
    FromRow, PgPool, Row, 
    migrate::Migrator, 
    postgres::{PgPoolOptions, PgRow},
};
use tracing_subscriber::{
    filter::Targets, 
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use crate::{
    app::{AppJson, AppPath, AppQuery, AppState}, auth::{ACCESS_TTL_SECS, AuthenticatedUser, hash_password, validate_email, validate_password, validate_username, verify_password}, error::{AppError, AppResult}, token::{Claims, hash_token, new_access_token, new_refresh_token, unix_now},
};

mod app;
mod auth;
mod error;
mod token;

#[derive(Deserialize)]
struct Filter {
    tag: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize)]
struct Asset {
    id: i64,
    name: String,
    tags: Vec<String>,
}

impl<'r> FromRow<'r, PgRow> for Asset {
    fn from_row(row: &'r PgRow) -> sqlx::Result<Self> {
        Ok(Asset {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            tags: row.try_get("tags")?,
        })
    }
}

#[derive(Deserialize)]
struct CreateAssetDto {
    name: String,
    tags: Vec<String>,
}

#[derive(Deserialize)]
struct PatchAssetDto {
    name: Option<String>,
    tags: Option<Vec<String>>,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let filter: Targets = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| "info".into())
        .parse()
        .expect("invalid RUST_LOG");

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(filter)
        .init();

    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is not set");
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .unwrap_or_else(|e| panic!("Failed to connect to postgres: {e}"));

    Migrator::new(std::path::Path::new("./migrations"))
        .await
        .unwrap_or_else(|e| panic!("Failed to read migrations: {e}"))
        .run(&db)
        .await
        .unwrap_or_else(|e| panic!("Failed to run migrations: {e}"));

    let jwt_secret = std::env::var("JWT_SECRET")
        .expect("JWT_SECRET is not set");

    let app = Router::new()
        // Routes
        .route("/", get(|| async { Html("<h1>Hello world!</h1>") }))
        .route("/assets/{id}", get(find).delete(delete).patch(patch))
        .route("/assets", get(list).post(create))
        .route("/me", get(me))
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
        // Layers
        .layer(tower_http::trace::TraceLayer::new_for_http())
        // State
        .with_state(AppState {
            db,
            jwt_secret: jwt_secret.into_bytes().into(),
        });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind 127.0.0.1:3000");

    tracing::info!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server error");
}

#[derive(Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
}

impl<'r> FromRow<'r, PgRow> for User {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        Ok(User { 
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

#[derive(Deserialize, Serialize)]
struct RefreshDto {
    pub refresh_token: String,
}

// TODO: add logout from all devices - delete all refresh tokens
// where user_id = AuthenticatedUser.id
async fn logout(
    State(state): State<AppState>,
    AppJson(body): AppJson<RefreshDto>,
) -> AppResult<StatusCode> {
    sqlx::query(
        "delete from refresh_tokens
        where token_hash = $1"
    )
        .bind(hash_token(&body.refresh_token))
        .execute(&state.db)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

async fn refresh(
    State(state): State<AppState>,
    AppJson(body): AppJson<RefreshDto>,
) -> AppResult<Json<TokensDto>> {
    // Begin transaction
    let mut tx = state.db.begin().await?;

    let user_id = sqlx::query_scalar::<_, i64>(
        "delete from refresh_tokens
        where token_hash = $1 and expires_at > now()
        returning user_id"
    )
        .bind(hash_token(&body.refresh_token))
        .fetch_optional(&mut *tx)
        .await?;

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

async fn register(
    State(db): State<PgPool>,
    AppJson(body): AppJson<RegisterDto>,
) -> AppResult<(StatusCode, Json<User>)> {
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

    let pswd_hash = hash_password(body.password)
        .await?;

    let user = sqlx::query_as::<_, User>(
        "insert into users (username, email, pswd_hash)
        values ($1, $2, $3) 
        returning id, username, email",
    )
        .bind(username)
        .bind(&email)
        .bind(&pswd_hash)
        .fetch_one(&db)
        .await?;

    Ok((StatusCode::CREATED, Json(user)))
}

async fn login(
    State(state): State<AppState>,
    AppJson(body): AppJson<LoginDto>,
) -> AppResult<Json<TokensDto>> {
    let (id, stored_hash) = sqlx::query_as::<_, (i64, String)>(
        "select id, pswd_hash from users
        where email = $1 or username = $2"
    )
        .bind(body.username_email.trim().to_lowercase())
        .bind(body.username_email.trim())
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized(AppError::INVALID_CREDENTIALS_MSG.into()))?;

    if !verify_password(body.password, stored_hash).await?
    {
        return Err(AppError::Unauthorized(AppError::INVALID_CREDENTIALS_MSG.into()));
    }

    let tokens = issue_tokens(
        &state.db, 
        id, 
        &state.jwt_secret,
    ).await?;
    
    Ok(Json(tokens))
}

pub async fn issue_tokens(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: i64,
    secret: &[u8],
) -> AppResult<TokensDto> {
    let (refresh_token, refresh_hash) = new_refresh_token()?;

    sqlx::query(
        "insert into refresh_tokens (token_hash, user_id, expires_at)
        values ($1, $2, now() + interval '30 days')"
    )
        .bind(&refresh_hash)
        .bind(user_id)
        .execute(executor)
        .await?;

    let claims = Claims { 
        sub: user_id, 
        exp: unix_now() + ACCESS_TTL_SECS,
    };
    let access_token = new_access_token(&claims, secret);

    Ok(TokensDto { 
        access_token, 
        refresh_token, 
        expires_in: ACCESS_TTL_SECS,
    })
}

async fn me(
    State(db): State<PgPool>,
    user: AuthenticatedUser,
) -> AppResult<Json<User>> {
    let user = sqlx::query_as::<_, User>(
        "select id, username, email from users
        where id = $1"
    )
        .bind(user.id)
        .fetch_optional(&db)
        .await?
        .ok_or_else(|| AppError::Unauthorized(AppError::INVALID_TOKEN_MSG.into()))?;

    Ok(Json(user))
}

async fn create(
    State(db): State<PgPool>,
    AppJson(input): AppJson<CreateAssetDto>,
) -> AppResult<(StatusCode, Json<Asset>)> {
    let asset = sqlx::query_as::<_, Asset>(
        "insert into assets (name, tags) 
        values ($1, $2) 
        returning id, name, tags",
    )
        .bind(&input.name)
        .bind(&input.tags)
        .fetch_one(&db)
        .await?;

    Ok((StatusCode::CREATED, Json(asset)))
}

async fn list(
    State(db): State<PgPool>,
    AppQuery(filter): AppQuery<Filter>,
) -> AppResult<Json<Vec<Asset>>> {
    if let Some(limit) = filter.limit && limit < 0 {
        return Err(AppError::Validation(format!("Limit must not be negative; {limit} found")))
    }

    let assets = sqlx::query_as::<_, Asset>(
        "select id, name, tags from assets
        where ($1::text is null or tags @> array[$1])
        order by id
        limit $2"
    )
        .bind(&filter.tag)
        .bind(filter.limit)
        .fetch_all(&db)
        .await?;

    Ok(Json(assets))
}

async fn delete(
    State(db): State<PgPool>,
    AppPath(id): AppPath<i64>,
) -> AppResult<StatusCode> {
    let result = sqlx::query(
        "delete from assets 
        where id = $1"
    )
        .bind(id)
        .execute(&db)
        .await?;

    if result.rows_affected() == 0 {
        Err(AppError::NotFound(format!("Asset {id} not found")))
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}

async fn patch(
    State(db): State<PgPool>,
    AppPath(id): AppPath<i64>,
    AppJson(patch): AppJson<PatchAssetDto>,
) -> AppResult<Json<Asset>> {
    let asset = sqlx::query_as::<_, Asset>(
        "update assets
        set name = coalesce($2, name),
            tags = coalesce($3, tags)
        where id = $1
        returning id, name, tags"
    )
        .bind(id)
        .bind(&patch.name)
        .bind(&patch.tags)
        .fetch_optional(&db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Asset {id} not found")))?;

    Ok(Json(asset))
}

async fn find(
    State(db): State<PgPool>,
    AppPath(id): AppPath<i64>,
) -> AppResult<Json<Asset>> {
    let asset = sqlx::query_as::<_, Asset>(
        "select id, name, tags from assets
        where id = $1"
    )
        .bind(id)
        .fetch_optional(&db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Asset {id} not found")))?;

    Ok(Json(asset))
}
