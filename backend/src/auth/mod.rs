use axum::{
    Router,
    routing::{get, post},
};

use crate::app::AppState;

mod db;
mod handlers;
mod password;
mod token;

pub mod dto;
pub mod extractor;
pub mod validation;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/me",               get(handlers::me))
        .route("/auth/register",    post(handlers::register))
        .route("/auth/login",       post(handlers::login))
        .route("/auth/refresh",     post(handlers::refresh))
        .route("/auth/logout",      post(handlers::logout))
}
