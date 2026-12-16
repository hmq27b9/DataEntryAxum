// models/data_entry_postgres.rs
use chrono::NaiveDateTime;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DataEntryPostgres {
    pub id: Uuid,
    pub field_a: String,
    pub field_b: String,
    pub field_c: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}