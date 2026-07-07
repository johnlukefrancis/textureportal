// Path: crates/textureportal_runtime/src/paths/mapping.rs
// Description: Shared output path mapping helpers and defaults.

use crate::paths::mapping_utils::{
    env_with_legacy, join_output_root, normalize_unc_for_io, normalize_win, strip_long_path_prefix,
    strip_long_path_prefix_if_possible,
};
pub use textureportal_contract::pipeline::{IoPath, OutputPaths, OutputPathsIo};

pub struct PathMapping {
    win_root: String,
    wsl_root: Option<String>,
    wsl_distro: String,
    output_root: Option<String>,
}

impl PathMapping {
    pub fn with_output_root(override_root: Option<String>) -> Self {
        let output_root = override_root
            .or_else(|| env_with_legacy("TEXTUREPORTAL_OUTPUT_DIR", "TEXTUREFORGE_OUTPUT_DIR"));
        Self {
            win_root: env_with_legacy("TEXTUREPORTAL_WIN_PATH", "TEXTUREFORGE_WIN_PATH")
                .unwrap_or_else(|| "C:\\path\\to\\textureportal".to_string()),
            wsl_root: env_with_legacy("TEXTUREPORTAL_WSL_PATH", "TEXTUREFORGE_WSL_PATH"),
            wsl_distro: env_with_legacy("TEXTUREPORTAL_WSL_DISTRO", "TEXTUREFORGE_WSL_DISTRO")
                .unwrap_or_else(|| "Ubuntu".to_string()),
            output_root: output_root.map(|value| normalize_unc_for_io(&value).unwrap_or(value)),
        }
    }

    pub fn default_output_dir(&self, input_path: &str) -> String {
        if let Some(root) = &self.output_root {
            return join_output_root(root, input_path);
        }
        let input_dir = std::path::Path::new(input_path)
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .to_string_lossy()
            .to_string();

        if !cfg!(target_os = "windows") {
            return join_output_root(&input_dir, input_path);
        }

        if let (Some(wsl_root), Some(relative)) = (&self.wsl_root, self.win_relative(&input_dir)) {
            let wsl_dir = format!("{}/{}", wsl_root.trim_end_matches('/'), relative);
            return join_output_root(&wsl_dir, input_path);
        }

        join_output_root(&input_dir, input_path)
    }

    pub fn output_subdir(&self, root: &str, input_path: &str) -> String {
        join_output_root(root, input_path)
    }

    pub fn resolve_output_dir(&self, output_dir: &str) -> (String, String) {
        if !cfg!(target_os = "windows") {
            return (output_dir.to_string(), output_dir.to_string());
        }
        let normalized = normalize_unc_for_io(output_dir);
        let output_dir = normalized.as_deref().unwrap_or(output_dir);

        if let Some(unc) = self.wsl_to_unc(output_dir) {
            return (unc, output_dir.to_string());
        }
        if let (Some(wsl_root), Some(relative)) = (&self.wsl_root, self.win_relative(output_dir)) {
            let wsl_dir = format!("{}/{}", wsl_root.trim_end_matches('/'), relative);
            let display = wsl_dir.clone();
            if let Some(unc) = self.wsl_to_unc(&wsl_dir) {
                return (unc, display);
            }
        }
        (output_dir.to_string(), output_dir.to_string())
    }

    pub fn map_output_paths(&self, paths: textureportal_core::OutputPaths) -> OutputPaths {
        if !cfg!(target_os = "windows") {
            return OutputPaths::from(paths);
        }
        let to_display = |path: std::path::PathBuf| -> String {
            let mut path_str = path.to_string_lossy().to_string();
            if let Some(stripped) = strip_long_path_prefix(&path_str) {
                path_str = stripped;
            }
            if let Some(normalized) = normalize_unc_for_io(&path_str) {
                path_str = normalized;
            }
            self.unc_to_wsl(&path_str).unwrap_or(path_str)
        };
        OutputPaths {
            base_color: to_display(paths.base_color),
            normal: to_display(paths.normal),
            ao: to_display(paths.ao),
            roughness: to_display(paths.roughness),
            metallic: to_display(paths.metallic),
            orm: to_display(paths.orm),
            height: to_display(paths.height),
            metadata: to_display(paths.metadata),
        }
    }

    pub fn map_output_paths_for_io(&self, paths: textureportal_core::OutputPaths) -> OutputPathsIo {
        let to_io = |path: std::path::PathBuf| -> IoPath {
            let path_str = path.to_string_lossy();
            self.map_output_path_for_io(path_str.as_ref())
        };
        OutputPathsIo {
            base_color: to_io(paths.base_color),
            normal: to_io(paths.normal),
            ao: to_io(paths.ao),
            roughness: to_io(paths.roughness),
            metallic: to_io(paths.metallic),
            orm: to_io(paths.orm),
            height: to_io(paths.height),
            metadata: to_io(paths.metadata),
        }
    }

    pub fn map_output_path_for_io(&self, path: &str) -> IoPath {
        if !cfg!(target_os = "windows") {
            return IoPath(path.to_string());
        }
        let mut path_str = path.to_string();
        if let Some(stripped) = strip_long_path_prefix_if_possible(&path_str) {
            path_str = stripped;
        }
        if let Some(normalized) = normalize_unc_for_io(&path_str) {
            path_str = normalized;
        }
        IoPath(path_str)
    }

    pub fn wsl_to_unc(&self, wsl_path: &str) -> Option<String> {
        if !cfg!(target_os = "windows") || !wsl_path.starts_with('/') {
            return None;
        }
        let stripped = wsl_path.trim_start_matches('/');
        Some(format!(
            "\\\\wsl$\\{}\\{}",
            self.wsl_distro,
            stripped.replace('/', "\\")
        ))
    }

    fn win_relative(&self, path: &str) -> Option<String> {
        if !cfg!(target_os = "windows") {
            return None;
        }
        let win_root = normalize_win(&self.win_root);
        let candidate = normalize_win(path);
        candidate.strip_prefix(&win_root).map(|relative| {
            relative
                .trim_start_matches('\\')
                .to_string()
                .replace('\\', "/")
        })
    }

    fn unc_to_wsl(&self, unc_path: &str) -> Option<String> {
        if !cfg!(target_os = "windows") {
            return None;
        }
        let wsl_root = self.wsl_root.as_ref()?;
        let normalized = normalize_unc_for_io(unc_path);
        let unc_path = normalized.as_deref().unwrap_or(unc_path);
        let unc_root = format!(
            "\\\\wsl$\\{}\\{}",
            self.wsl_distro,
            wsl_root.trim_start_matches('/').replace('/', "\\")
        );
        let root_norm = unc_root.to_lowercase();
        let path_norm = unc_path.to_lowercase();
        if !path_norm.starts_with(&root_norm) {
            return None;
        }
        let rel = unc_path[unc_root.len()..]
            .trim_start_matches('\\')
            .replace('\\', "/");
        if rel.is_empty() {
            Some(wsl_root.clone())
        } else {
            Some(format!("{}/{}", wsl_root.trim_end_matches('/'), rel))
        }
    }
}
