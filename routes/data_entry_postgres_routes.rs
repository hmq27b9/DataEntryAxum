// routes/data_entry_postgres_routes.rs
use crate::config::app_state::AppState;
use crate::controllers::data_entry_postgres_controller as ctrl;
use axum::{
    routing::{get, put},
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

pub async fn postgres_page() -> Response {
    read_view("dataEntryPostgresPages/dataEntryPostgres.html")
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/data-entry-postgres", get(ctrl::list).post(ctrl::create))
        .route(
            "/api/data-entry-postgres/{id}",
            put(ctrl::update).delete(ctrl::remove),
        )
}