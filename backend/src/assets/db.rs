use sqlx::PgExecutor;

use super::dto::AssetDto;

pub async fn insert_asset(
    executor: impl PgExecutor<'_>,
    owner_id: i64,
    name: &str,
    tags: &[String],
) -> sqlx::Result<AssetDto> {
    sqlx::query_as::<_, AssetDto>(
        "insert into assets (name, owner_id, tags)
        values ($1, $2, $3)
        returning id, owner_id, name, tags",
    )
        .bind(name)
        .bind(owner_id)
        .bind(tags)
        .fetch_one(executor)
        .await
}

pub async fn list_assets(
    executor: impl PgExecutor<'_>,
    tag: Option<&str>,
    limit: Option<i64>,
) -> sqlx::Result<Vec<AssetDto>> {
    sqlx::query_as::<_, AssetDto>(
        "select id, owner_id, name, tags from assets
        where ($1::text is null or tags @> array[$1])
        order by id
        limit $2"
    )
        .bind(tag)
        .bind(limit)
        .fetch_all(executor)
        .await
}

pub async fn find_asset(
    executor: impl PgExecutor<'_>,
    id: i64,
) -> sqlx::Result<Option<AssetDto>> {
    sqlx::query_as::<_, AssetDto>(
        "select id, owner_id, name, tags from assets
        where id = $1"
    )
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn update_asset(
    executor: impl PgExecutor<'_>,
    id: i64,
    owner_id: i64,
    name: Option<&str>,
    tags: Option<&[String]>,
) -> sqlx::Result<Option<AssetDto>> {
    sqlx::query_as::<_, AssetDto>(
        "update assets
        set name = coalesce($3, name),
            tags = coalesce($4, tags)
        where id = $1 and owner_id = $2
        returning id, owner_id, name, tags"
    )
        .bind(id)
        .bind(owner_id)
        .bind(name)
        .bind(tags)
        .fetch_optional(executor)
        .await
}

pub async fn delete_asset(
    executor: impl PgExecutor<'_>,
    id: i64,
    owner_id: i64,
) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "delete from assets
        where id = $1 and owner_id = $2"
    )
        .bind(id)
        .bind(owner_id)
        .execute(executor)
        .await?;

    Ok(result.rows_affected() > 0)
}
