use serde::Deserialize;

use crate::utils::js_cmds;

#[derive(Clone, Debug, Deserialize)]
pub struct ScreenshotDirectoryResult {
    pub valid: bool,
    pub cur_path: String,
}

pub async fn get_screenshot_dir() -> Result<String, String> {
    js_cmds::call("get_screenshot_dir", serde_json::json!({})).await
}

pub async fn choose_screenshot_dir() -> Result<ScreenshotDirectoryResult, String> {
    js_cmds::call("req_screenshot_dir", serde_json::json!({})).await
}
