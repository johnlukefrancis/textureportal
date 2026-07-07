// Path: crates/textureportal_runtime/src/paths/mapping_utils.rs
// Description: Shared path normalization utilities.

const MAX_PATH: usize = 260;

pub fn normalize_win(path: &str) -> String {
    path.replace('/', "\\").to_lowercase()
}

pub fn env_with_legacy(primary: &str, legacy: &str) -> Option<String> {
    std::env::var(primary)
        .ok()
        .or_else(|| std::env::var(legacy).ok())
        .and_then(|value| {
            let cleaned = sanitize_env_value(&value);
            if cleaned.is_empty() {
                None
            } else {
                Some(cleaned)
            }
        })
}

pub fn normalize_unc_for_io(path: &str) -> Option<String> {
    let lower = path.to_lowercase();
    let prefix = "\\\\wsl.localhost\\";
    if lower.starts_with(prefix) {
        let rest = &path[prefix.len()..];
        return Some(format!("\\\\wsl$\\{rest}"));
    }
    let long_prefix = "\\\\?\\unc\\wsl.localhost\\";
    if lower.starts_with(long_prefix) {
        let rest = &path[long_prefix.len()..];
        return Some(format!("\\\\?\\UNC\\wsl$\\{rest}"));
    }
    None
}

pub fn strip_long_path_prefix(path: &str) -> Option<String> {
    let unc_prefix = "\\\\?\\UNC\\";
    if let Some(rest) = path.strip_prefix(unc_prefix) {
        return Some(format!("\\\\{rest}"));
    }
    let local_prefix = "\\\\?\\";
    path.strip_prefix(local_prefix).map(str::to_string)
}

pub fn strip_long_path_prefix_if_possible(path: &str) -> Option<String> {
    let stripped = strip_long_path_prefix(path)?;
    if !cfg!(target_os = "windows") || stripped.len() < MAX_PATH {
        return Some(stripped);
    }
    None
}

pub fn join_output_root(root: &str, input_path: &str) -> String {
    let stem = std::path::Path::new(input_path)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("TexturePortal_Output");
    let sanitized = sanitize_component(stem);
    std::path::Path::new(root)
        .join(format!("{sanitized}_Output"))
        .to_string_lossy()
        .to_string()
}

pub fn maybe_prefix_long_path(path: &str) -> String {
    if !cfg!(target_os = "windows") || path.starts_with("\\\\?\\") || path.len() < MAX_PATH {
        return path.to_string();
    }
    if path.starts_with("\\\\") {
        let trimmed = path.trim_start_matches("\\\\");
        return format!("\\\\?\\UNC\\{trimmed}");
    }
    if is_drive_path(path) {
        return format!("\\\\?\\{path}");
    }
    path.to_string()
}

fn sanitize_env_value(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !ch.is_control())
        .collect::<String>()
        .trim()
        .to_string()
}

fn sanitize_component(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn is_drive_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 3 && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/')
}
