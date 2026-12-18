use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Row, postgres::PgRow};

#[derive(Serialize)]
pub struct AssetDto {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
    pub tags: Vec<String>,
}

impl<'r> FromRow<'r, PgRow> for AssetDto {
    fn from_row(row: &'r PgRow) -> sqlx::Result<Self> {
        Ok(AssetDto {
            id: row.try_get("id")?,
            owner_id: row.try_get("owner_id")?,
            name: row.try_get("name")?,
            tags: row.try_get("tags")?,
        })
    }
}

#[derive(Deserialize)]
pub struct Filter {
    pub tag: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Deserialize)]
pub struct CreateAssetDto {
    pub name: String,
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
pub struct PatchAssetDto {
    pub name: Option<String>,
    pub tags: Option<Vec<String>>,
}
