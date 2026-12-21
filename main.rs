// main.rs
mod config;
mod controllers;
mod models;
mod routes;

use axum::{middleware, routing::get, Router};
use config::app_state::AppState;
use controllers::auth_controller::require_auth;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    // Fail at startup, not on the first login.
    assert!(
        std::env::var("JWT_SECRET").is_ok_and(|s| !s.is_empty()),
        "JWT_SECRET missing from .env"
    );

    let state = AppState {
        pg: config::postgres_config::pool().await,
        mongo: config::mongo_config::database().await,
    };

    // Every data-entry API route requires a valid token.
    let protected = Router::new()
        .merge(routes::data_entry_postgres_routes::router())
        .merge(routes::data_entry_mongo_routes::router())
        .route_layer(middleware::from_fn(require_auth));

    let app = Router::new()
        .route("/login", get(routes::auth_routes::login_page))
        .route("/dashboard", get(routes::auth_routes::dashboard_page))
        .route("/data-entry-postgres", get(routes::data_entry_postgres_routes::postgres_page))
        .route("/data-entry-mongo", get(routes::data_entry_mongo_routes::mongo_page))
        .merge(routes::auth_routes::router())
        .merge(protected)
        .nest_service("/viewsWebVanilla", ServeDir::new("viewsWebVanilla"))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}