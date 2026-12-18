// Path: src-tauri/src/lib/obs/run_log_dir.rs
// Description: Resolve log directory and per-run NDJSON file paths.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use textureportal_runtime::paths::{env_with_legacy, normalize_unc_for_io};

const LOG_DIR_ENV: &str = "TEXTUREPORTAL_LOG_DIR";

pub fn resolve_log_dir() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let default_log_dir = resolve_repo_root_runtime()
        .or_else(|| resolve_repo_root_manifest(&manifest_dir).filter(|root| is_repo_root(root)))
        .map(|root| root.join("logs"))
        .unwrap_or_else(|| {
            dirs::data_local_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("TexturePortal")
                .join("logs")
        });

    if let Ok(val) = std::env::var(LOG_DIR_ENV) {
        let trimmed = val.trim();
        if !trimmed.is_empty() {
            let override_path = PathBuf::from(trimmed);
            if is_repo_log_override(&override_path, &default_log_dir) {
                return override_path;
            }
        }
    }

    default_log_dir
}

/// Creates the run log file and writes run_latest.txt. Returns (log_path, file).
pub fn create_run_log_file() -> Result<(PathBuf, fs::File), String> {
    let log_dir = resolve_log_dir();
    fs::create_dir_all(&log_dir)
        .map_err(|e| format!("failed to create log dir {}: {e}", log_dir.display()))?;

    let stamp = now_unix_ms();
    let filename = format!("tp_run_{stamp}.ndjson");
    let log_path = log_dir.join(&filename);

    let file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| format!("failed to open run log {}: {e}", log_path.display()))?;

    let latest_path = log_dir.join("run_latest.txt");
    if let Ok(mut latest) = fs::File::create(&latest_path) {
        let _ = writeln!(latest, "{}", log_path.display());
    }

    Ok((log_path, file))
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn resolve_repo_root_runtime() -> Option<PathBuf> {
    let exe_path = std::env::current_exe().ok()?;
    let mut cursor = exe_path.parent()?.to_path_buf();
    for _ in 0..8 {
        if is_repo_root(&cursor) {
            return Some(cursor);
        }
        cursor = cursor.parent()?.to_path_buf();
    }
    None
}

fn resolve_repo_root_manifest(manifest_dir: &Path) -> Option<PathBuf> {
    if is_wsl_path(manifest_dir) {
        return None;
    }
    Some(manifest_dir.parent().unwrap_or(manifest_dir).to_path_buf())
}

fn is_repo_root(path: &Path) -> bool {
    path.join("src-tauri").is_dir() && path.join("app").is_dir()
}

fn is_wsl_path(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    raw.starts_with("\\\\wsl$") || raw.starts_with("/home/")
}

fn is_repo_log_override(override_path: &Path, default_log_dir: &Path) -> bool {
    if normalize_log_path(override_path) == normalize_log_path(default_log_dir) {
        return true;
    }
    if let Some(wsl_logs) = resolve_wsl_log_dir() {
        if normalize_log_path(override_path) == normalize_log_path(&wsl_logs) {
            return true;
        }
    }
    false
}

fn normalize_log_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn resolve_wsl_log_dir() -> Option<PathBuf> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    let wsl_root = env_with_legacy("TEXTUREPORTAL_WSL_PATH", "TEXTUREFORGE_WSL_PATH")?;
    if let Some(normalized) = normalize_unc_for_io(&wsl_root) {
        return Some(PathBuf::from(format!(
            "{}\\logs",
            normalized.trim_end_matches('\\')
        )));
    }
    if !wsl_root.starts_with('/') {
        return None;
    }
    let distro = env_with_legacy("TEXTUREPORTAL_WSL_DISTRO", "TEXTUREFORGE_WSL_DISTRO")
        .unwrap_or_else(|| "Ubuntu".to_string());
    let trimmed = wsl_root.trim_start_matches('/').trim_end_matches('/');
    Some(PathBuf::from(format!(
        "\\\\wsl$\\{}\\{}\\logs",
        distro,
        trimmed.replace('/', "\\")
    )))
}
