// routes/pages_routes.rs
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use std::path::PathBuf;

fn read_view(rel: &str) -> Response {
    let path = PathBuf::from("views").join(rel);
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

pub async fn postgres_page() -> Response {
    read_view("dataEntryPostgresPages/dataEntryPostgres.html")
}

pub async fn mongo_page() -> Response {
    read_view("dataEntryMongoPages/dataEntryMongo.html")
}