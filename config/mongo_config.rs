// config/mongo_config.rs
use mongodb::{Client, Database};
use std::env;

pub async fn database() -> Database {
    let uri = env::var("MONGODB_URI")
        .or_else(|_| env::var("MONGO_URI"))
        .expect("MONGODB_URI missing from .env");

    let db_name = extract_db_from_uri(&uri)
        .or_else(|| env::var("MONGODB_DB").ok())
        .unwrap_or_else(|| "dataentry_mongo".to_string());

    let client = Client::with_uri_str(&uri)
        .await
        .expect("failed to connect to mongo");
    client.database(&db_name)
}

fn extract_db_from_uri(uri: &str) -> Option<String> {
    let after_scheme = uri.splitn(2, "://").nth(1)?;
    let after_host = after_scheme.splitn(2, '/').nth(1)?;
    let db = after_host.splitn(2, '?').next()?;
    if db.is_empty() { None } else { Some(db.to_string()) }
}