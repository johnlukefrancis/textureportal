// Path: crates/textureportal_watch/src/categorizer.rs
// Description: Categorize parsed filenames into configured categories.

use crate::config::Config;
use crate::parser::ParsedFilename;

pub fn categorize(parsed: &ParsedFilename, config: &Config) -> String {
    let description_lower = parsed.description.to_lowercase();

    for category in &config.categories {
        for pattern in &category.patterns {
            if description_lower.contains(&pattern.to_lowercase()) {
                return category.name.clone();
            }
        }
    }

    config.fallback.name.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Category;
    use crate::parser::parse_midjourney_filename;
    use std::path::PathBuf;

    fn test_config() -> Config {
        Config {
            watch_dir: PathBuf::from("/tmp"),
            output_dir: PathBuf::from("/tmp"),
            categories: vec![
                Category {
                    name: "film_grain".to_string(),
                    patterns: vec!["Film_grain".to_string(), "grain_texture".to_string()],
                },
                Category {
                    name: "bloom".to_string(),
                    patterns: vec!["bloom".to_string(), "glow".to_string()],
                },
            ],
            fallback: crate::config::Fallback {
                name: "uncategorized".to_string(),
            },
        }
    }

    #[test]
    fn test_categorize_film_grain() {
        let filename =
            "johnluke_Film_grain_texture_harsh_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_0.png";
        let parsed = parse_midjourney_filename(filename).unwrap();
        let category = categorize(&parsed, &test_config());
        assert_eq!(category, "film_grain");
    }

    #[test]
    fn test_categorize_bloom() {
        let filename =
            "johnluke_Soft_glow_bloom_texture_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_0.png";
        let parsed = parse_midjourney_filename(filename).unwrap();
        let category = categorize(&parsed, &test_config());
        assert_eq!(category, "bloom");
    }

    #[test]
    fn test_categorize_fallback() {
        let filename = "johnluke_Random_stuff_here_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_0.png";
        let parsed = parse_midjourney_filename(filename).unwrap();
        let category = categorize(&parsed, &test_config());
        assert_eq!(category, "uncategorized");
    }

    #[test]
    fn test_case_insensitive() {
        let filename = "johnluke_FILM_GRAIN_loud_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_0.png";
        let parsed = parse_midjourney_filename(filename).unwrap();
        let category = categorize(&parsed, &test_config());
        assert_eq!(category, "film_grain");
    }
}
