
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use sqlx::{
    FromRow, Pool, Postgres, Row, 
    migrate::Migrator, 
    postgres::{PgPoolOptions, PgRow}
};
use tracing_subscriber::{
    filter::Targets, 
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use crate::{app::{AppJson, AppPath, AppQuery}, error::{AppError, AppResult}};

mod app;
mod error;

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

    let app = Router::new()
        .route("/", get(|| async { "Hello world!" }))
        .route("/assets/{id}", get(find).delete(delete).patch(patch))
        .route("/assets", get(list).post(create))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind 127.0.0.1:3000");

    tracing::info!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server error");
}

async fn create(
    State(db): State<Pool<Postgres>>,
    AppJson(input): AppJson<CreateAssetDto>,
) -> AppResult<(StatusCode, Json<Asset>)> {
    let asset = sqlx::query_as::<_, Asset>(
        "INSERT INTO assets (name, tags) 
        VALUES ($1, $2) 
        RETURNING id, name, tags",
    )
        .bind(&input.name)
        .bind(&input.tags)
        .fetch_one(&db)
        .await?;

    Ok((StatusCode::CREATED, Json(asset)))
}

async fn list(
    State(db): State<Pool<Postgres>>,
    AppQuery(filter): AppQuery<Filter>,
) -> AppResult<Json<Vec<Asset>>> {
    if let Some(limit) = filter.limit && limit < 0 {
        return Err(AppError::Validation(format!("Limit must not be 0; {limit} found")))
    }

    let assets = sqlx::query_as::<_, Asset>(
        "SELECT id, name, tags FROM assets
        WHERE ($1::text IS NULL OR tags @> ARRAY[$1])
        ORDER BY id
        LIMIT $2"
    )
        .bind(&filter.tag)
        .bind(filter.limit)
        .fetch_all(&db)
        .await?;

    Ok(Json(assets))
}

async fn delete(
    State(db): State<Pool<Postgres>>,
    AppPath(id): AppPath<i64>,
) -> AppResult<StatusCode> {
    let result = sqlx::query(
        "DELETE FROM assets 
        WHERE id = $1"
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
    State(db): State<Pool<Postgres>>,
    AppPath(id): AppPath<i64>,
    AppJson(patch): AppJson<PatchAssetDto>,
) -> AppResult<Json<Asset>> {
    let asset = sqlx::query_as::<_, Asset>(
        "UPDATE assets
        SET name = COALESCE($2, name),
            tags = COALESCE($3, tags)
        WHERE id = $1
        RETURNING id, name, tags"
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
    State(db): State<Pool<Postgres>>,
    AppPath(id): AppPath<i64>,
) -> AppResult<Json<Asset>> {
    let asset = sqlx::query_as::<_, Asset>(
        "SELECT id, name, tags FROM assets
        WHERE id = $1"
    )
        .bind(id)
        .fetch_optional(&db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Asset {id} not found")))?;

    Ok(Json(asset))
}
