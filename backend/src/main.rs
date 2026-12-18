use axum::Router;
use sqlx::{PgPool, migrate::Migrator, postgres::PgPoolOptions};
use tracing_subscriber::{
    filter::Targets,
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use crate::app::AppState;

mod app;
mod assets;
mod auth;
mod error;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    init_logger();

    let db = init_db().await;
    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET is not set");

    let app = Router::new()
        // Routes
        .merge(auth::router())
        .merge(assets::router())
        // Layers
        .layer(tower_http::trace::TraceLayer::new_for_http())
        // State
        .with_state(AppState {
            db,
            jwt_secret: jwt_secret.into_bytes().into(),
        });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap_or_else(|e| panic!("Failed to bind 127.0.0.1:3000: {e}"));

    tracing::info!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app)
        .await
        .unwrap_or_else(|e| panic!("Server error: {e}"));
}

async fn init_db() -> PgPool {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is not set");
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url).await
        .unwrap_or_else(|e| panic!("Failed to connect to postgres: {e}"));

    Migrator::new(std::path::Path::new("./migrations")).await
        .unwrap_or_else(|e| panic!("Failed to read migrations: {e}"))
        .run(&db).await
        .unwrap_or_else(|e| panic!("Failed to run migrations: {e}"));

    db
}

fn init_logger() {
    let filter: Targets = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| "info".into())
        .parse()
        .expect("invalid RUST_LOG");

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(filter)
        .init();
}