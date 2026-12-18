use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const MODEL_FILE_NAME: &str = "tpnet_v3_r6_fp16.onnx";
pub const MODEL_DISPLAY_NAME: &str = "Neural";
pub const MODEL_EXPECTED_BYTES: u64 = 806_658_167;
pub const MODEL_SHA256: &str = "211ef2110a42f5afed4794211321909a597b5b1054bb7117234eb8c7472b6ff3";
pub const DEFAULT_MODEL_DOWNLOAD_URL: &str = "https://github.com/johnlukefrancis/textureportal/releases/download/models-neural/tpnet_v3_r6_fp16.onnx";

#[cfg(target_os = "windows")]
pub const ORT_DYLIB_NAME: &str = "onnxruntime.dll";
#[cfg(target_os = "macos")]
pub const ORT_DYLIB_NAME: &str = "libonnxruntime.dylib";
#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub const ORT_DYLIB_NAME: &str = "libonnxruntime.so";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct NeuralRuntimeStatus {
    pub available: bool,
    pub model_name: String,
    pub model_path: Option<String>,
    pub ort_path: Option<String>,
    pub detail: String,
}

pub fn neural_runtime_status() -> NeuralRuntimeStatus {
    #[cfg(target_arch = "wasm32")]
    {
        NeuralRuntimeStatus {
            available: false,
            model_name: MODEL_DISPLAY_NAME.to_string(),
            model_path: None,
            ort_path: None,
            detail: "neural_unavailable_in_browser_wasm".to_string(),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let model = discover_model_path();
        let ort = discover_ort_dylib_path(model.as_deref());
        let available = model.is_some() && ort.is_some();
        let detail = match (&model, &ort) {
            (Some(_), Some(_)) => "ready".to_string(),
            (None, Some(_)) => "neural model not installed".to_string(),
            (Some(_), None) => format!("missing ONNX Runtime library ({ORT_DYLIB_NAME})"),
            (None, None) => format!("neural model and {ORT_DYLIB_NAME} not installed"),
        };
        NeuralRuntimeStatus {
            available,
            model_name: MODEL_DISPLAY_NAME.to_string(),
            model_path: model.map(|p| p.to_string_lossy().to_string()),
            ort_path: ort.map(|p| p.to_string_lossy().to_string()),
            detail,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn resolve_model_download_url() -> String {
    if let Ok(raw) = std::env::var("TEXTUREPORTAL_MODEL_URL") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    DEFAULT_MODEL_DOWNLOAD_URL.to_string()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn resolve_model_install_dir() -> Option<PathBuf> {
    if let Ok(env_dir) = std::env::var("TEXTUREPORTAL_MODEL_DIR") {
        let trimmed = env_dir.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    #[cfg(target_os = "windows")]
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let trimmed = local_app_data.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed).join("TexturePortal").join("models"));
        }
    }
    #[cfg(target_os = "macos")]
    if let Ok(home) = std::env::var("HOME") {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return Some(
                PathBuf::from(trimmed)
                    .join("Library")
                    .join("Application Support")
                    .join("TexturePortal")
                    .join("models"),
            );
        }
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            let trimmed = xdg.trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed).join("textureportal").join("models"));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            let trimmed = home.trim();
            if !trimmed.is_empty() {
                return Some(
                    PathBuf::from(trimmed)
                        .join(".local")
                        .join("share")
                        .join("textureportal")
                        .join("models"),
                );
            }
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn is_valid_installed_model(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.is_file() && m.len() == MODEL_EXPECTED_BYTES)
        .unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn discover_model_path() -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("TEXTUREPORTAL_MODEL_PATH") {
        let trimmed = env_path.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Ok(env_dir) = std::env::var("TEXTUREPORTAL_MODEL_DIR") {
        let trimmed = env_dir.trim();
        if !trimmed.is_empty() {
            let candidate = PathBuf::from(trimmed).join(MODEL_FILE_NAME);
            return is_valid_installed_model(&candidate).then_some(candidate);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for rel in [
                format!("models/{MODEL_FILE_NAME}"),
                MODEL_FILE_NAME.to_string(),
                format!("../models/{MODEL_FILE_NAME}"),
            ] {
                let candidate = dir.join(rel);
                if is_valid_installed_model(&candidate) {
                    return Some(candidate);
                }
            }
        }
    }
    if let Some(install_dir) = resolve_model_install_dir() {
        let installed = install_dir.join(MODEL_FILE_NAME);
        if is_valid_installed_model(&installed) {
            return Some(installed);
        }
    }
    if let Ok(mut cur) = std::env::current_dir() {
        for _ in 0..5 {
            let candidate = cur.join("models").join(MODEL_FILE_NAME);
            if is_valid_installed_model(&candidate) {
                return Some(candidate);
            }
            if !cur.pop() {
                break;
            }
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub fn discover_ort_dylib_path(model_path: Option<&Path>) -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("TEXTUREPORTAL_ORT_DYLIB_PATH") {
        let trimmed = env_path.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for rel in [
                ORT_DYLIB_NAME.to_string(),
                format!("ort/{ORT_DYLIB_NAME}"),
                format!("runtime-win/{ORT_DYLIB_NAME}"),
            ] {
                let candidate = dir.join(rel);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let installed = PathBuf::from(local_app_data)
            .join("TexturePortal")
            .join(ORT_DYLIB_NAME);
        if installed.is_file() {
            return Some(installed);
        }
    }
    if let Some(model) = model_path {
        if let Some(parent) = model.parent() {
            for candidate in [
                parent.join(ORT_DYLIB_NAME),
                parent.join("..").join(ORT_DYLIB_NAME),
            ] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}
