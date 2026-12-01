use chrono::{ DateTime, Utc };
use optional_struct::optional_struct;
use serde::{ Deserialize, Serialize };

#[optional_struct]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenshotEntry {
    pub name: String,
    pub date: DateTime<Utc>,
    pub path: String,
}

#[optional_struct]
#[derive(Clone, PartialEq, Eq)]
pub struct ScreenshotEntryData {
    pub name: String,
    pub date: DateTime<Utc>,
    pub path: String,
    pub data_path: String,
}

impl ScreenshotEntry {
    pub fn with_data_path(&self, data_path: String) -> ScreenshotEntryData {
        ScreenshotEntryData {
            name: self.name.clone(),
            date: self.date.clone(),
            path: self.path.clone(),
            data_path,
        }
    }
}
