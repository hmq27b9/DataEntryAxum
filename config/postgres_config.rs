// config/postgres_config.rs
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;

pub async fn pool() -> PgPool {
    let uri = env::var("POSTGRES_URI")
        .or_else(|_| env::var("PostgresConnection"))
        .expect("POSTGRES_URI missing from .env");

    PgPoolOptions::new()
        .max_connections(5)
        .connect(&uri)
        .await
        .expect("failed to connect to postgres")
}