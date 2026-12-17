use std::{collections::BTreeMap, sync::{Arc, RwLock}};

use axum::{
    Json, Router,
    extract::{
        FromRequest, FromRequestParts, Path, Query, Request, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::json;

pub enum AppError {
    NotFound(String),
    Validation(String),
    Rejection(StatusCode, String),
    Internal(String),
}

impl From<JsonRejection> for AppError {
    fn from(r: JsonRejection) -> Self {
        AppError::Rejection(r.status(), r.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(r: PathRejection) -> Self {
        AppError::Rejection(r.status(), r.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(r: QueryRejection) -> Self {
        AppError::Rejection(r.status(), r.body_text())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, "not_found", msg),
            AppError::Validation(msg) => (StatusCode::UNPROCESSABLE_ENTITY, "validation", msg),
            AppError::Rejection(status, msg) => (status, "bad_request", msg),
            AppError::Internal(msg) => {
                eprintln!("internal error occurred: {msg}");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal server error".into())
            }
        };
        (status, Json(json!({ "error": code, "message": message }))).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;

pub struct AppJson<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for AppJson<T> {
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state).await?;
        Ok(AppJson(value))
    }
}

pub struct AppPath<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned + Send> FromRequestParts<S> for AppPath<T> {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Path(value) = Path::<T>::from_request_parts(parts, state).await?;
        Ok(AppPath(value))
    }
}

pub struct AppQuery<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned + Send> FromRequestParts<S> for AppQuery<T> {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(value) = Query::<T>::from_request_parts(parts, state).await?;
        Ok(AppQuery(value))
    }
}

#[derive(Default)]
struct Store {
    assets: BTreeMap<u32, Asset>,
    next_id: u32,
}

#[derive(Deserialize)]
struct Filter {
    tag: Option<String>,
    limit: Option<usize>,
}

type SharedStore = Arc<RwLock<Store>>;

struct Asset {
    name: String,
    tags: Vec<String>,
}

#[derive(Serialize)]
struct GetAssetDto {
    id: u32,
    name: String,
    tags: Vec<String>,
}

impl GetAssetDto {
    pub fn from_asset(asset: &Asset, id: u32) -> GetAssetDto {
        GetAssetDto {
            id,
            name: asset.name.clone(),
            tags: asset.tags.clone(),
        }
    }
}

#[derive(Deserialize)]
struct CreateAssetDto {
    name: String,
    tags: Vec<String>,
}

impl From<CreateAssetDto> for Asset {
    fn from(dto: CreateAssetDto) -> Self {
        Asset {
            name: dto.name,
            tags: dto.tags,
        }
    }
}

#[derive(Deserialize)]
struct PatchAssetDto {
    name: Option<String>,
    tags: Option<Vec<String>>,
}

#[tokio::main]
async fn main() {
    let store = SharedStore::default();

    let app = Router::new()
        .route("/", get(|| async { "Hello world!" }))
        .route("/assets/{id}", get(find).delete(delete).patch(patch))
        .route("/assets", get(list).post(create))
        .with_state(store);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind 127.0.0.1:3000");

    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server error");
}

async fn create(
    State(store): State<SharedStore>,
    AppJson(input): AppJson<CreateAssetDto>,
) -> (StatusCode, Json<GetAssetDto>) {
    let mut store = store.write().unwrap();
    store.next_id += 1;
    let id = store.next_id;

    let asset = Asset::from(input);
    let dto = GetAssetDto::from_asset(&asset, id);
    store.assets.insert(id, asset);

    (StatusCode::CREATED, Json(dto))
}

async fn list(
    State(store): State<SharedStore>,
    AppQuery(filter): AppQuery<Filter>,
) -> Json<Vec<GetAssetDto>> {
    let store = store.read().unwrap();
    Json(
        store.assets
            .iter()
            .filter(|(_, asset)| if let Some(tag) = &filter.tag {
                asset.tags.contains(tag)
            } else {
                true
            })
            .take(filter.limit.unwrap_or(usize::MAX))
            .map(|(id, asset)| GetAssetDto::from_asset(asset, *id))
            .collect()
    )
}

async fn delete(
    State(store): State<SharedStore>,
    AppPath(id): AppPath<u32>,
) -> AppResult<StatusCode> {
    let mut store = store.write().unwrap();
    store.assets.remove(&id)
        .ok_or_else(|| AppError::NotFound(format!("asset {id} not found")))?;

    Ok(StatusCode::NO_CONTENT)
}

async fn patch(
    State(store): State<SharedStore>,
    AppPath(id): AppPath<u32>,
    AppJson(patch): AppJson<PatchAssetDto>,
) -> AppResult<Json<GetAssetDto>> {
    let mut store = store.write().unwrap();
    let asset = store.assets.get_mut(&id)
        .ok_or_else(|| AppError::NotFound(format!("asset {id} not found")))?;

    if let Some(name) = patch.name {
        asset.name = name;
    }
    if let Some(tags) = patch.tags {
        asset.tags = tags;
    }

    Ok(Json(GetAssetDto::from_asset(asset, id)))
}

async fn find(
    State(store): State<SharedStore>,
    AppPath(id): AppPath<u32>,
) -> AppResult<Json<GetAssetDto>> {
    let store = store.read().unwrap();
    let asset = store.assets.get(&id)
        .ok_or_else(|| AppError::NotFound(format!("asset {id} not found")))?;

    Ok(Json(GetAssetDto::from_asset(asset, id)))
}
