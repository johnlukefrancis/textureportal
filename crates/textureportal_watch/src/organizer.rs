// Path: crates/textureportal_watch/src/organizer.rs
// Description: Organize files into category folders.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::categorizer::categorize;
use crate::config::Config;
use crate::parser::{parse_midjourney_filename, ParsedFilename};

#[derive(Debug)]
pub struct OrganizeResult {
    pub source: PathBuf,
    pub destination: PathBuf,
    #[allow(dead_code)] // Used in tests
    pub category: String,
    #[allow(dead_code)] // For debugging/future use
    pub parsed: ParsedFilename,
}

pub fn plan_organize(source: &Path, config: &Config) -> Result<Option<OrganizeResult>> {
    let filename = source
        .file_name()
        .and_then(|s| s.to_str())
        .context("Invalid filename")?;

    let parsed = match parse_midjourney_filename(filename) {
        Some(p) => p,
        None => return Ok(None),
    };

    let category = categorize(&parsed, config);
    let output_filename = parsed.output_filename();

    let destination = config.output_dir.join(&category).join(&output_filename);

    Ok(Some(OrganizeResult {
        source: source.to_path_buf(),
        destination,
        category,
        parsed,
    }))
}

pub fn execute_organize(result: &OrganizeResult, dry_run: bool) -> Result<()> {
    if dry_run {
        println!(
            "[dry-run] {} -> {}",
            result.source.display(),
            result.destination.display()
        );
        return Ok(());
    }

    if let Some(parent) = result.destination.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
    }

    std::fs::rename(&result.source, &result.destination).with_context(|| {
        format!(
            "Failed to move {} to {}",
            result.source.display(),
            result.destination.display()
        )
    })?;

    println!(
        "Moved: {} -> {}",
        result.source.display(),
        result.destination.display()
    );

    Ok(())
}

pub fn organize_file(source: &Path, config: &Config, dry_run: bool) -> Result<bool> {
    match plan_organize(source, config)? {
        Some(result) => {
            execute_organize(&result, dry_run)?;
            Ok(true)
        }
        None => Ok(false),
    }
}

pub fn organize_directory(dir: &Path, config: &Config, dry_run: bool) -> Result<(usize, usize)> {
    let mut organized = 0;
    let mut skipped = 0;

    let entries = std::fs::read_dir(dir)
        .with_context(|| format!("Failed to read directory: {}", dir.display()))?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        if !matches!(ext.to_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp") {
            continue;
        }

        match organize_file(&path, config, dry_run) {
            Ok(true) => organized += 1,
            Ok(false) => {
                println!("Skipped (not Midjourney format): {}", path.display());
                skipped += 1;
            }
            Err(e) => {
                eprintln!("Error processing {}: {}", path.display(), e);
                skipped += 1;
            }
        }
    }

    Ok((organized, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Category, Fallback};
    use std::path::PathBuf;

    fn test_config() -> Config {
        Config {
            watch_dir: PathBuf::from("/tmp/watch"),
            output_dir: PathBuf::from("/tmp/output"),
            categories: vec![Category {
                name: "film_grain".to_string(),
                patterns: vec!["Film_grain".to_string()],
            }],
            fallback: Fallback {
                name: "uncategorized".to_string(),
            },
        }
    }

    #[test]
    fn test_plan_organize_valid() {
        let source = PathBuf::from(
            "/input/johnluke_Film_grain_texture_harsh_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_0.png",
        );
        let result = plan_organize(&source, &test_config()).unwrap().unwrap();

        assert_eq!(result.category, "film_grain");
        assert!(result.destination.starts_with("/tmp/output/film_grain"));
        assert!(result.destination.to_str().unwrap().contains("260ac2ee"));
    }

    #[test]
    fn test_plan_organize_invalid() {
        let source = PathBuf::from("/input/random_file.png");
        let result = plan_organize(&source, &test_config()).unwrap();
        assert!(result.is_none());
    }
}
