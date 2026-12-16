// controllers/data_entry_postgres_controller.rs
use crate::config::app_state::AppState;
use crate::models::data_entry_postgres::DataEntryPostgres;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryDto {
    pub field_a: Option<String>,
    pub field_b: Option<String>,
    pub field_c: Option<String>,
}

fn error(status: StatusCode, message: impl ToString) -> Response {
    (status, Json(json!({ "error": message.to_string() }))).into_response()
}

fn server_error(e: sqlx::Error) -> Response {
    error(StatusCode::INTERNAL_SERVER_ERROR, e)
}

fn required(value: Option<String>) -> Option<String> {
    value.filter(|s| !s.trim().is_empty())
}

fn entry_response(status: StatusCode, entry: DataEntryPostgres) -> Response {
    (status, Json(json!({ "entry": entry }))).into_response()
}

pub async fn list(State(state): State<AppState>) -> Response {
    match sqlx::query_as::<_, DataEntryPostgres>(
        "SELECT id, field_a, field_b, field_c, created_at, updated_at \
         FROM data_entry_postgres ORDER BY created_at DESC",
    )
    .fetch_all(&state.pg)
    .await
    {
        Ok(entries) => Json(json!({ "entries": entries })).into_response(),
        Err(e) => server_error(e),
    }
}

pub async fn create(State(state): State<AppState>, Json(dto): Json<EntryDto>) -> Response {
    let (Some(field_a), Some(field_b)) = (required(dto.field_a), required(dto.field_b)) else {
        return error(StatusCode::BAD_REQUEST, "field_a and field_b are required");
    };

    let now = chrono::Utc::now().naive_utc();
    let entry = DataEntryPostgres {
        id: Uuid::new_v4(),
        field_a,
        field_b,
        field_c: dto.field_c,
        created_at: now,
        updated_at: now,
    };

    let result = sqlx::query(
        "INSERT INTO data_entry_postgres (id, field_a, field_b, field_c, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(entry.id)
    .bind(&entry.field_a)
    .bind(&entry.field_b)
    .bind(&entry.field_c)
    .bind(entry.created_at)
    .bind(entry.updated_at)
    .execute(&state.pg)
    .await;

    match result {
        Ok(_) => entry_response(StatusCode::CREATED, entry),
        Err(e) => server_error(e),
    }
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(dto): Json<EntryDto>,
) -> Response {
    let (Some(field_a), Some(field_b)) = (required(dto.field_a), required(dto.field_b)) else {
        return error(StatusCode::BAD_REQUEST, "field_a and field_b are required");
    };

    let row = sqlx::query_as::<_, DataEntryPostgres>(
        "UPDATE data_entry_postgres \
         SET field_a=$2, field_b=$3, field_c=$4, updated_at=NOW() AT TIME ZONE 'utc' \
         WHERE id=$1 \
         RETURNING id, field_a, field_b, field_c, created_at, updated_at",
    )
    .bind(id)
    .bind(field_a)
    .bind(field_b)
    .bind(dto.field_c)
    .fetch_optional(&state.pg)
    .await;

    match row {
        Ok(Some(entry)) => entry_response(StatusCode::OK, entry),
        Ok(None) => error(StatusCode::NOT_FOUND, "Entry not found"),
        Err(e) => server_error(e),
    }
}

pub async fn remove(State(state): State<AppState>, Path(id): Path<Uuid>) -> Response {
    match sqlx::query("DELETE FROM data_entry_postgres WHERE id=$1")
        .bind(id)
        .execute(&state.pg)
        .await
    {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => server_error(e),
    }
}