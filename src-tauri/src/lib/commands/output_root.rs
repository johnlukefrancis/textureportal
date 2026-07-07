// Path: src-tauri/src/lib/commands/output_root.rs
// Description: Tauri commands for output root get/set/open/pick.

use std::path::Path;

use serde::Serialize;

use crate::paths::output_root_state::OutputRootState;
use crate::ui::open::open_in_file_manager;
use textureportal_runtime::paths::env_with_legacy;

#[derive(Serialize, Clone)]
pub struct OutputRootInfo {
    pub effective_path: Option<String>,
    pub source: String,
    pub env_value: Option<String>,
    pub sync_warning: Option<String>,
}

fn build_info(state: &OutputRootState) -> OutputRootInfo {
    let override_val = state.get();
    let env_value = env_with_legacy("TEXTUREPORTAL_OUTPUT_DIR", "TEXTUREFORGE_OUTPUT_DIR");
    let (effective_path, source) = if let Some(ref ov) = override_val {
        (Some(ov.clone()), "override".to_string())
    } else if let Some(ref ev) = env_value {
        (Some(ev.clone()), "env".to_string())
    } else {
        (None, "none".to_string())
    };
    let sync_warning = effective_path.as_ref().and_then(|p| {
        let win_path = env_with_legacy("TEXTUREPORTAL_WIN_PATH", "TEXTUREFORGE_WIN_PATH");
        if let Some(wp) = win_path {
            let norm_p = p.replace('\\', "/").to_lowercase();
            let norm_wp = wp.replace('\\', "/").to_lowercase();
            if norm_p.starts_with(&norm_wp) {
                return Some(format!(
                    "Warning: path is inside TEXTUREPORTAL_WIN_PATH ({}). rsync --delete during sync may remove outputs.",
                    wp
                ));
            }
        }
        None
    });
    OutputRootInfo {
        effective_path,
        source,
        env_value,
        sync_warning,
    }
}

#[tauri::command]
pub async fn get_output_root(
    state: tauri::State<'_, OutputRootState>,
) -> Result<OutputRootInfo, String> {
    Ok(build_info(&state))
}

#[tauri::command]
pub async fn set_output_root(
    path: Option<String>,
    state: tauri::State<'_, OutputRootState>,
) -> Result<OutputRootInfo, String> {
    if let Some(ref p) = path {
        if p.trim().is_empty() {
            state.set(None);
        } else {
            let dir = Path::new(p);
            if !dir.exists() {
                std::fs::create_dir_all(dir)
                    .map_err(|e| format!("Failed to create output directory: {e}"))?;
            }
            state.set(Some(p.clone()));
        }
    } else {
        state.set(None);
    }
    Ok(build_info(&state))
}

#[tauri::command]
pub async fn open_output_root(state: tauri::State<'_, OutputRootState>) -> Result<String, String> {
    let effective = state.effective();
    let path_str = effective.ok_or_else(|| "No output root configured".to_string())?;
    let path = Path::new(&path_str);
    if !path.exists() {
        std::fs::create_dir_all(path)
            .map_err(|e| format!("Failed to create output directory: {e}"))?;
    }
    open_in_file_manager(path)?;
    Ok(path_str)
}

#[tauri::command]
pub async fn pick_output_root() -> Result<Option<String>, String> {
    let result = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Choose Output Root")
            .pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.map(|p| p.to_string_lossy().to_string()))
}
