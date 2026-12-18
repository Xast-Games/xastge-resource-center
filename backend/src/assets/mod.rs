use axum::{Router, routing::get};

use crate::app::AppState;

mod db;
mod handlers;

pub mod dto;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/assets/{id}",  get(handlers::find).delete(handlers::delete).patch(handlers::patch))
        .route("/assets",       get(handlers::list).post(handlers::create))
}
