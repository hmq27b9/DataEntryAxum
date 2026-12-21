// routes/auth_routes.rs
use crate::config::app_state::AppState;
use crate::controllers::auth_controller;
use axum::{
    routing::{get, post},
    Router,
};
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use std::path::PathBuf;

fn read_view(rel: &str) -> Response {
    let path = PathBuf::from("viewsWebVanilla").join(rel);
    match std::fs::read_to_string(&path) {
        Ok(html) => Html(html).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "view not found").into_response(),
    }
}

pub async fn login_page() -> Response {
    read_view("starterPages/login.html")
}

pub async fn dashboard_page() -> Response {
    read_view("starterPages/dashboard.html")
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/login", post(auth_controller::login))
        .route("/api/auth/logout", post(auth_controller::logout))
        .route("/api/auth/me", get(auth_controller::me))
}