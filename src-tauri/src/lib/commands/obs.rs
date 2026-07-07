// Path: src-tauri/src/lib/commands/obs.rs
// Description: Tauri commands for observability (run log and debug console).

use crate::obs::AppRunLogger;
use crate::ui::open::open_in_file_manager;
use textureportal_contract::obs::{AppLogEntry, AppLogRequest};

#[tauri::command]
pub async fn obs_log_frontend(
    request: AppLogRequest,
    logger: tauri::State<'_, AppRunLogger>,
) -> Result<(), String> {
    logger.log_from_frontend(request);
    Ok(())
}

#[tauri::command]
pub async fn obs_log_snapshot(
    max: u32,
    logger: tauri::State<'_, AppRunLogger>,
) -> Result<Vec<AppLogEntry>, String> {
    Ok(logger.snapshot(max))
}

#[tauri::command]
pub async fn obs_log_path(logger: tauri::State<'_, AppRunLogger>) -> Result<String, String> {
    let path = logger.current_log_path();
    if path.is_empty() {
        return Err("run log not initialized".to_string());
    }
    Ok(path)
}

#[tauri::command]
pub async fn obs_open_logs_dir() -> Result<String, String> {
    let log_dir = crate::obs::run_log_dir::resolve_log_dir();
    if !log_dir.exists() {
        return Err(format!("logs dir does not exist: {}", log_dir.display()));
    }
    open_in_file_manager(&log_dir)?;
    Ok(log_dir.to_string_lossy().to_string())
}
