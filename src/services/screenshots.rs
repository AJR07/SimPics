use simpics_shared::{OptionalScreenshotEntry, ScreenshotEntry};

use crate::utils::js_cmds;

pub async fn get_all() -> Result<Vec<ScreenshotEntry>, String> {
    js_cmds::call("get_full_table", serde_json::Value::Null).await
}

pub async fn update_entry(id: i64, updated: OptionalScreenshotEntry) -> Result<bool, String> {
    js_cmds::call(
        "update_entry",
        serde_json::json!({
            "id": id,
            "updated": updated,
        }),
    )
    .await
}
