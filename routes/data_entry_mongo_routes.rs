// routes/data_entry_mongo_routes.rs
use crate::config::app_state::AppState;
use crate::controllers::data_entry_mongo_controller as ctrl;
use axum::{
    routing::{get, put},
    Router,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/data-entry-mongo", get(ctrl::list).post(ctrl::create))
        .route(
            "/api/data-entry-mongo/{id}",
            put(ctrl::update).delete(ctrl::remove),
        )
}