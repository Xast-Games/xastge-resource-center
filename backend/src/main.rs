use std::{collections::HashMap, sync::{Arc, RwLock}};

use axum::{
    Json, Router, extract::{Path, State}, routing::{get, post},
};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};

#[derive(Default)]
struct Store {
    assets: HashMap<u32, Asset>,
    next_id: u32,
}

type SharedStore = Arc<RwLock<Store>>;

#[derive(Clone, Serialize, Deserialize)]
struct Asset {
    name: String,
}

#[tokio::main]
async fn main() {
    let store = SharedStore::default();

    let app = Router::new()
        .route("/", get(|| async { "Hello world!" }))
        .route("/assets/{id}", get(find))
        .route("/assets", get(list))
        .route("/assets", post(create))
        .with_state(store);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind 127.0.0.1:3000");

    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server error");
}

async fn create(
    State(store): State<SharedStore>,
    Json(input): Json<Asset>,
) -> StatusCode {
    let mut store = store.write().unwrap();
    store.next_id += 1;
    let id = store.next_id;
    store.assets.insert(id, input);

    StatusCode::ACCEPTED
}

async fn list(
    State(store): State<SharedStore>,
) -> Json<Vec<Asset>> {
    let store = store.read().unwrap();
    Json(store.assets.values().cloned().collect())
}

async fn find(
    State(store): State<SharedStore>,
    Path(id): Path<u32>
) -> Result<Json<String>, StatusCode> {
    if let Some(found) = store.read().unwrap().assets.get(&id) {
        Ok(Json(found.name.clone()))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}
