use chrono::{DateTime, Utc};
use optional_struct::optional_struct;
use serde::{Deserialize, Serialize};

#[optional_struct]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenshotEntry {
    pub id: i64,
    pub name: String,
    pub date_file: DateTime<Utc>,
    pub path: String,
    pub is_favorite: bool,
    pub notes: String,
    pub tags: Vec<String>,
    pub simulator: Option<String>,
    pub aircraft: Option<String>,
    pub date_sim: Option<DateTime<Utc>>,
    pub phase_of_flight: Option<String>,
    pub latitude: Option<i32>,
    pub longitude: Option<i32>,
    pub altitude: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenshotEntryData {
    pub entry: ScreenshotEntry,
    pub data_path: String,
}

impl ScreenshotEntry {
    pub fn with_data_path(&self, data_path: String) -> ScreenshotEntryData {
        ScreenshotEntryData {
            entry: self.clone(),
            data_path,
        }
    }
}

