// Path: crates/textureportal_watch/src/config.rs
// Description: Load watch config and category definitions.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
pub struct Config {
    pub watch_dir: PathBuf,
    pub output_dir: PathBuf,
    pub categories: Vec<Category>,
    pub fallback: Fallback,
}

#[derive(Debug, Deserialize)]
pub struct Category {
    pub name: String,
    pub patterns: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Fallback {
    pub name: String,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        let config: Config = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;

        Ok(config)
    }
}

impl Default for Fallback {
    fn default() -> Self {
        Fallback {
            name: "uncategorized".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_config() {
        let toml_content = r#"
watch_dir = "/tmp/watch"
output_dir = "/tmp/output"

[[categories]]
name = "film_grain"
patterns = ["Film_grain", "grain_texture"]

[[categories]]
name = "bloom"
patterns = ["bloom", "glow"]

[fallback]
name = "other"
"#;
        let config: Config = toml::from_str(toml_content).unwrap();

        assert_eq!(config.watch_dir, PathBuf::from("/tmp/watch"));
        assert_eq!(config.categories.len(), 2);
        assert_eq!(config.categories[0].name, "film_grain");
        assert_eq!(config.fallback.name, "other");
    }
}
