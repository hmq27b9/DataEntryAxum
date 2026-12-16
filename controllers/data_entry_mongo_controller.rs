// controllers/data_entry_mongo_controller.rs
use crate::config::app_state::AppState;
use crate::models::data_entry_mongo::{DataEntryMongo, DataEntryMongoJson};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    options::ReturnDocument,
    Collection,
};
use serde::Deserialize;
use serde_json::json;

const COLLECTION_NAME: &str = "data_entry_mongo";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryDto {
    pub field_a: Option<String>,
    pub field_b: Option<String>,
    pub field_c: Option<String>,
}

fn collection(state: &AppState) -> Collection<DataEntryMongo> {
    state.mongo.collection(COLLECTION_NAME)
}

fn error(status: StatusCode, message: impl ToString) -> Response {
    (status, Json(json!({ "error": message.to_string() }))).into_response()
}

fn server_error(e: mongodb::error::Error) -> Response {
    error(StatusCode::INTERNAL_SERVER_ERROR, e)
}

fn required(value: Option<String>) -> Option<String> {
    value.filter(|s| !s.trim().is_empty())
}

fn entry_response(status: StatusCode, entry: DataEntryMongo) -> Response {
    let entry = DataEntryMongoJson::from(entry);
    (status, Json(json!({ "entry": entry }))).into_response()
}

pub async fn list(State(state): State<AppState>) -> Response {
    let cursor = match collection(&state).find(doc! {}).await {
        Ok(c) => c,
        Err(e) => return server_error(e),
    };

    match cursor.try_collect::<Vec<_>>().await {
        Ok(entries) => {
            let entries: Vec<DataEntryMongoJson> =
                entries.into_iter().map(DataEntryMongoJson::from).collect();
            Json(json!({ "entries": entries })).into_response()
        }
        Err(e) => server_error(e),
    }
}

pub async fn create(State(state): State<AppState>, Json(dto): Json<EntryDto>) -> Response {
    let (Some(field_a), Some(field_b)) = (required(dto.field_a), required(dto.field_b)) else {
        return error(StatusCode::BAD_REQUEST, "field_a and field_b are required");
    };

    let now = DateTime::now();
    let entry = DataEntryMongo {
        id: ObjectId::new(),
        field_a,
        field_b,
        field_c: dto.field_c,
        created_at: now,
        updated_at: now,
    };

    match collection(&state).insert_one(&entry).await {
        Ok(_) => entry_response(StatusCode::CREATED, entry),
        Err(e) => server_error(e),
    }
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(dto): Json<EntryDto>,
) -> Response {
    let Ok(oid) = ObjectId::parse_str(&id) else {
        return error(StatusCode::BAD_REQUEST, "Invalid id");
    };
    let (Some(field_a), Some(field_b)) = (required(dto.field_a), required(dto.field_b)) else {
        return error(StatusCode::BAD_REQUEST, "field_a and field_b are required");
    };

    let set = doc! {
        "field_a": field_a,
        "field_b": field_b,
        "field_c": dto.field_c,
        "updated_at": DateTime::now(),
    };
    match collection(&state)
        .find_one_and_update(doc! { "_id": oid }, doc! { "$set": set })
        .return_document(ReturnDocument::After)
        .await
    {
        Ok(Some(entry)) => entry_response(StatusCode::OK, entry),
        Ok(None) => error(StatusCode::NOT_FOUND, "Entry not found"),
        Err(e) => server_error(e),
    }
}

pub async fn remove(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let Ok(oid) = ObjectId::parse_str(&id) else {
        return error(StatusCode::BAD_REQUEST, "Invalid id");
    };

    match collection(&state).delete_one(doc! { "_id": oid }).await {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => server_error(e),
    }
}