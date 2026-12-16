// config/app_state.rs
use mongodb::Database;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pg: PgPool,
    pub mongo: Database,
}