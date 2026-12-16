// routes/data_entry_postgres_routes.rs
use crate::config::app_state::AppState;
use crate::controllers::data_entry_postgres_controller as ctrl;
use axum::{
    routing::{get, put},
    Router,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/data-entry-postgres", get(ctrl::list).post(ctrl::create))
        .route(
            "/api/data-entry-postgres/{id}",
            put(ctrl::update).delete(ctrl::remove),
        )
}