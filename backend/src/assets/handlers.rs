use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use crate::{
    app::{AppJson, AppPath, AppQuery}, 
    auth::extractor::AuthenticatedUser, 
    error::{AppError, AppResult},
};

use super::{
    db,
    dto::{AssetDto, CreateAssetDto, Filter, PatchAssetDto},
};

pub async fn create(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    AppJson(input): AppJson<CreateAssetDto>,
) -> AppResult<(StatusCode, Json<AssetDto>)> {
    let asset = db::insert_asset(
        &pool, 
        user.id,
        &input.name, 
        &input.tags
    ).await?;

    Ok((StatusCode::CREATED, Json(asset)))
}

pub async fn list(
    State(pool): State<PgPool>,
    AppQuery(filter): AppQuery<Filter>,
) -> AppResult<Json<Vec<AssetDto>>> {
    if let Some(limit) = filter.limit && limit < 0 {
        return Err(AppError::Validation(format!("Limit must not be negative; {limit} found")))
    }

    let assets = db::list_assets(&pool, filter.tag.as_deref(), filter.limit).await?;

    Ok(Json(assets))
}

pub async fn delete(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    AppPath(id): AppPath<i64>,
) -> AppResult<StatusCode> {
    if db::delete_asset(&pool, id, user.id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound(format!("Asset {id} not found")))
    }
}

pub async fn patch(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    AppPath(id): AppPath<i64>,
    AppJson(patch): AppJson<PatchAssetDto>,
) -> AppResult<Json<AssetDto>> {
    let asset = db::update_asset(
        &pool, 
        id,
        user.id,
        patch.name.as_deref(), 
        patch.tags.as_deref(),
    )
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Asset {id} not found")))?;

    Ok(Json(asset))
}

pub async fn find(
    State(pool): State<PgPool>,
    AppPath(id): AppPath<i64>,
) -> AppResult<Json<AssetDto>> {
    let asset = db::find_asset(&pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Asset {id} not found")))?;

    Ok(Json(asset))
}
