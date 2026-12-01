use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_wasm_bindgen::to_value;
use wasm_bindgen::prelude::*;
use js_sys::Function;

#[wasm_bindgen]
extern "C" {
     #[wasm_bindgen(js_name = convertFileSrc, js_namespace = ["__TAURI__", "core"])]
    pub fn convert_file_src(file_path: &str) -> String;

    #[wasm_bindgen(catch, js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], catch)]
    pub async fn listen(
        event: &str,
        handler: &Closure<dyn FnMut(JsValue)>,
    ) -> Result<JsValue, JsValue>;
}

// Calls a Tauri command and converts every failure mode into a `String` error.
pub async fn call<T: DeserializeOwned>(cmd: &str, args: Value) -> Result<T, String> {
    let args = to_value(&args).map_err(|e| format!("Serialize error: {e}"))?;

    let result = invoke(cmd, args)
        .await
        .map_err(|e| e.as_string().unwrap_or_else(|| "Unknown error".into()))?;

    serde_wasm_bindgen::from_value(result).map_err(|e| format!("Deserialize error: {e}"))
}

pub fn unlisten(listener: JsValue) -> Result<(), String> {
    let function = listener
        .dyn_ref::<Function>()
        .ok_or_else(|| "Tauri returned an invalid unlisten function".to_string())?;

    function
        .call0(&JsValue::NULL)
        .map(|_| ())
        .map_err(|error| {
            error
                .as_string()
                .unwrap_or_else(|| "Failed to remove event listener".to_string())
        })
}