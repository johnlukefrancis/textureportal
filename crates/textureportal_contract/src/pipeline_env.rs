// Path: crates/textureportal_contract/src/pipeline_env.rs
// Description: Env snapshot helper for pipeline contracts.

use crate::pipeline_types::EnvSnapshot;

impl EnvSnapshot {
    pub fn capture() -> Self {
        Self {
            textureportal_output_dir: env_value("TEXTUREPORTAL_OUTPUT_DIR"),
            textureportal_win_path: env_value("TEXTUREPORTAL_WIN_PATH"),
            textureportal_wsl_path: env_value("TEXTUREPORTAL_WSL_PATH"),
            textureportal_wsl_distro: env_value("TEXTUREPORTAL_WSL_DISTRO"),
            textureforge_output_dir: env_value("TEXTUREFORGE_OUTPUT_DIR"),
            textureforge_win_path: env_value("TEXTUREFORGE_WIN_PATH"),
            textureforge_wsl_path: env_value("TEXTUREFORGE_WSL_PATH"),
            textureforge_wsl_distro: env_value("TEXTUREFORGE_WSL_DISTRO"),
        }
    }
}

fn env_value(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .and_then(|value| if value.is_empty() { None } else { Some(value) })
}
