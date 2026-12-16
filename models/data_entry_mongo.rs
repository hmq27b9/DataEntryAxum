// models/data_entry_mongo.rs
use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataEntryMongo {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub field_a: String,
    pub field_b: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_c: Option<String>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataEntryMongoJson {
    pub id: String,
    pub field_a: String,
    pub field_b: String,
    pub field_c: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<DataEntryMongo> for DataEntryMongoJson {
    fn from(m: DataEntryMongo) -> Self {
        Self {
            id: m.id.to_hex(),
            field_a: m.field_a,
            field_b: m.field_b,
            field_c: m.field_c,
            created_at: m.created_at.try_to_rfc3339_string().unwrap_or_default(),
            updated_at: m.updated_at.try_to_rfc3339_string().unwrap_or_default(),
        }
    }
}