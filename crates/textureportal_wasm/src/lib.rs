// Path: crates/textureportal_wasm/src/lib.rs
// Description: wasm-bindgen exports for the browser TexturePortal app.

use js_sys::{Array, Object, Reflect, Uint8Array};
use serde::Serialize;
use textureportal_core::analysis::analyze_tileability;
use textureportal_core::io::fs::load_rgb_linear_from_memory;
#[cfg(not(target_arch = "wasm32"))]
use textureportal_core::pipeline::memory::derive_pbr_maps_memory;
#[cfg(target_arch = "wasm32")]
use textureportal_core::pipeline::memory::derive_pbr_maps_memory_async;
use textureportal_core::pipeline::memory::MemoryArtifact;
use textureportal_core::{material_profile_catalog, SurfaceIntent};
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowserGpuDiagnostics {
    global_scope: String,
    secure_context: Option<bool>,
    cross_origin_isolated: Option<bool>,
    #[serde(flatten)]
    core: textureportal_core::GpuRuntimeDiagnostics,
}

#[wasm_bindgen]
pub async fn derive_texture(
    input_name: String,
    input_bytes: Vec<u8>,
    intent_json: String,
) -> Result<JsValue, JsValue> {
    let intent: SurfaceIntent = serde_json::from_str(&intent_json)
        .map_err(|err| js_error(format!("invalid SurfaceIntent JSON: {err}")))?;
    #[cfg(target_arch = "wasm32")]
    let output = derive_pbr_maps_memory_async(&input_name, &input_bytes, intent)
        .await
        .map_err(|err| js_error(err.to_string()))?;
    #[cfg(not(target_arch = "wasm32"))]
    let output = derive_pbr_maps_memory(&input_name, &input_bytes, intent)
        .map_err(|err| js_error(err.to_string()))?;

    let result = Object::new();
    set(&result, "artifacts", &artifacts_to_js(&output.artifacts)?)?;
    set(&result, "metadata", &to_js_value(&output.metadata)?)?;
    set(&result, "stats", &to_js_value(&output.stats)?)?;
    set(
        &result,
        "surfaceIntent",
        &to_js_value(&output.surface_intent)?,
    )?;
    set(
        &result,
        "durationMs",
        &JsValue::from_f64(output.duration_ms as f64),
    )?;
    Ok(result.into())
}

#[wasm_bindgen]
pub fn analyze_tileability_bytes(input_bytes: Vec<u8>) -> Result<JsValue, JsValue> {
    let loaded =
        load_rgb_linear_from_memory(&input_bytes).map_err(|err| js_error(err.to_string()))?;
    let report = analyze_tileability(&loaded.image);
    to_js_value(&report)
}

#[wasm_bindgen]
pub fn default_surface_intent() -> Result<JsValue, JsValue> {
    to_js_value(&SurfaceIntent::default())
}

#[wasm_bindgen]
pub fn material_profiles() -> Result<JsValue, JsValue> {
    to_js_value(&material_profile_catalog())
}

#[wasm_bindgen]
pub async fn gpu_diagnostics() -> Result<JsValue, JsValue> {
    let diagnostics = BrowserGpuDiagnostics {
        global_scope: global_constructor_name(),
        secure_context: global_bool("isSecureContext"),
        cross_origin_isolated: global_bool("crossOriginIsolated"),
        core: textureportal_core::runtime_info::gpu_runtime_diagnostics_async().await,
    };
    to_js_value(&diagnostics)
}

fn artifacts_to_js(artifacts: &[MemoryArtifact]) -> Result<JsValue, JsValue> {
    let array = Array::new();
    for artifact in artifacts {
        let object = Object::new();
        set(&object, "name", &JsValue::from_str(&artifact.name))?;
        set(
            &object,
            "mediaType",
            &JsValue::from_str(&artifact.media_type),
        )?;
        set(
            &object,
            "bytes",
            &Uint8Array::from(artifact.bytes.as_slice()).into(),
        )?;
        array.push(&object);
    }
    Ok(array.into())
}

fn set(object: &Object, key: &str, value: &JsValue) -> Result<(), JsValue> {
    Reflect::set(object, &JsValue::from_str(key), value)
        .map(|_| ())
        .map_err(|err| js_error(format!("failed to set {key}: {:?}", err)))
}

fn js_error_from(error: impl std::fmt::Display) -> JsValue {
    js_error(error.to_string())
}

fn to_js_value<T: Serialize + ?Sized>(value: &T) -> Result<JsValue, JsValue> {
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(js_error_from)
}

fn js_error(message: String) -> JsValue {
    js_sys::Error::new(&message).into()
}

fn global_bool(field: &str) -> Option<bool> {
    Reflect::get(&js_sys::global(), &JsValue::from_str(field))
        .ok()
        .and_then(|value| value.as_bool())
}

fn global_constructor_name() -> String {
    let global = js_sys::global();
    Reflect::get(&global, &JsValue::from_str("constructor"))
        .ok()
        .and_then(|constructor| Reflect::get(&constructor, &JsValue::from_str("name")).ok())
        .and_then(|value| value.as_string())
        .unwrap_or_else(|| "unknown".to_string())
}
