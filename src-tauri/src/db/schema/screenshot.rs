use sea_orm::entity::prelude::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use optional_struct::*;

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
    pub tags: Vec<String>,  // TODO: Change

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

impl ActiveModelBehavior for ActiveModel {}