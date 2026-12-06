use sea_orm::entity::prelude::*;
use sea_orm::{TryGetableFromJson, Value};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use optional_struct::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tags(pub Vec<String>);

impl TryGetableFromJson for Tags {}

impl From<Tags> for Value {
    fn from(tags: Tags) -> Self {
        Value::Json(serde_json::to_value(tags).ok().map(Box::new))
    }
}

impl sea_orm::sea_query::ValueType for Tags {
    fn try_from(value: Value) -> Result<Self, sea_orm::sea_query::ValueTypeErr> {
        match value {
            Value::Json(Some(value)) =>
                serde_json::from_value(*value).map_err(|_| sea_orm::sea_query::ValueTypeErr),
            _ => Err(sea_orm::sea_query::ValueTypeErr),
        }
    }

    fn type_name() -> String {
        "Tags".to_owned()
    }

    fn array_type() -> sea_orm::sea_query::ArrayType {
        sea_orm::sea_query::ArrayType::Json
    }

    fn column_type() -> sea_orm::sea_query::ColumnType {
        sea_orm::sea_query::ColumnType::Json
    }
}

//^ UPDATE update_entry if u change properties here

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "ScreenshotEntry")]
#[optional_struct]
#[derive(Serialize, Deserialize)]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = true)]
    pub id: i64,
    // ^ file metadata
    pub name: String,
    pub date_file: DateTime<Utc>,
    pub path: String,

    // ^ user input
    pub is_favorite: bool,
    pub notes: String,
    pub tags: Tags,

    // ^ sim metadata
    pub simulator: Option<String>,  // TODO: Change
    pub aircraft: Option<String>,
    pub date_sim: Option<DateTime<Utc>>,
    pub phase_of_flight: Option<String>, // TODO: Change

    // Coordinates are stored as millionths of a degree; both are present or absent together.
    pub latitude: Option<i32>,
    pub longitude: Option<i32>,
    pub altitude: Option<i32>, // integer feet

}

impl From<Model> for simpics_shared::ScreenshotEntry {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
            date_file: model.date_file,
            path: model.path,
            is_favorite: model.is_favorite,
            notes: model.notes,
            tags: model.tags.0,
            simulator: model.simulator,
            aircraft: model.aircraft,
            date_sim: model.date_sim,
            phase_of_flight: model.phase_of_flight,
            latitude: model.latitude,
            longitude: model.longitude,
            altitude: model.altitude,
        }
    }
}

impl ActiveModelBehavior for ActiveModel {}