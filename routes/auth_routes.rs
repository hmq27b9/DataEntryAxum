// routes/auth_routes.rs
use crate::config::app_state::AppState;
use crate::controllers::auth_controller;
use axum::{
    routing::{get, post},
    Router,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/login", post(auth_controller::login))
        .route("/api/auth/logout", post(auth_controller::logout))
        .route("/api/auth/me", get(auth_controller::me))
}