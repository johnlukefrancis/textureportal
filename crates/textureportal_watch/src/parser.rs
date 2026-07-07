// Path: crates/textureportal_watch/src/parser.rs
// Description: Parse Midjourney filename metadata.

use regex::Regex;
use std::sync::LazyLock;

static UUID_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"_([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})_(\d)").unwrap()
});

static FILLER_WORDS: &[&str] = &[
    "texture", "the", "and", "with", "of", "a", "an", "in", "on", "for",
];

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedFilename {
    pub user: String,
    pub description: String,
    pub keywords: Vec<String>,
    pub uuid_short: String,
    pub uuid_full: String,
    pub variant: u8,
    pub extension: String,
}

impl ParsedFilename {
    pub fn output_filename(&self) -> String {
        let keywords_str = if self.keywords.is_empty() {
            "unknown".to_string()
        } else {
            self.keywords.join("_").to_lowercase()
        };
        format!(
            "{}_{}_{}.{}",
            keywords_str, self.uuid_short, self.variant, self.extension
        )
    }
}

pub fn parse_midjourney_filename(filename: &str) -> Option<ParsedFilename> {
    let (stem, extension) = split_extension(filename)?;

    let captures = UUID_RE.captures(stem)?;
    let uuid_full = captures.get(1)?.as_str().to_string();
    let uuid_short = uuid_full[..8].to_string();
    let variant: u8 = captures.get(2)?.as_str().parse().ok()?;

    let uuid_match = captures.get(0)?;
    let before_uuid = &stem[..uuid_match.start()];

    let first_underscore = before_uuid.find('_')?;
    let user = before_uuid[..first_underscore].to_string();
    let description = before_uuid[first_underscore + 1..].to_string();

    let keywords = extract_keywords(&description);

    Some(ParsedFilename {
        user,
        description,
        keywords,
        uuid_short,
        uuid_full,
        variant,
        extension: extension.to_string(),
    })
}

fn split_extension(filename: &str) -> Option<(&str, &str)> {
    let dot_pos = filename.rfind('.')?;
    if dot_pos == 0 || dot_pos == filename.len() - 1 {
        return None;
    }
    Some((&filename[..dot_pos], &filename[dot_pos + 1..]))
}

fn extract_keywords(description: &str) -> Vec<String> {
    let words: Vec<&str> = description
        .split(|c: char| c == '_' || c == '-' || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .collect();

    let meaningful: Vec<String> = words
        .iter()
        .filter(|w| !FILLER_WORDS.contains(&w.to_lowercase().as_str()))
        .take(4)
        .map(|s| s.to_string())
        .collect();

    if meaningful.is_empty() {
        words.iter().take(2).map(|s| s.to_string()).collect()
    } else {
        meaningful
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_standard_midjourney() {
        let filename = "johnluke_Film_grain_texture_harsh_retro_35mm_grit_chunky_crys_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_0.png";
        let parsed = parse_midjourney_filename(filename).unwrap();

        assert_eq!(parsed.user, "johnluke");
        assert_eq!(parsed.uuid_short, "260ac2ee");
        assert_eq!(parsed.variant, 0);
        assert_eq!(parsed.extension, "png");
        assert!(parsed.keywords.contains(&"Film".to_string()));
        assert!(parsed.keywords.contains(&"grain".to_string()));
    }

    #[test]
    fn test_parse_variant_numbers() {
        for v in 0..4 {
            let filename = format!(
                "johnluke_Test_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_{}.png",
                v
            );
            let parsed = parse_midjourney_filename(&filename).unwrap();
            assert_eq!(parsed.variant, v);
        }
    }

    #[test]
    fn test_parse_complex_description() {
        let filename = "johnluke_Stochastic_chromatic_noise_field_ultra-dense_multico_942c9fa5-8f1f-4f54-ab5a-cd0e2dbf2272_2.png";
        let parsed = parse_midjourney_filename(filename).unwrap();

        assert_eq!(parsed.uuid_short, "942c9fa5");
        assert_eq!(parsed.variant, 2);
        assert!(parsed.keywords.len() <= 4);
    }

    #[test]
    fn test_output_filename() {
        let filename = "johnluke_Film_grain_texture_harsh_retro_35mm_grit_chunky_crys_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_0.png";
        let parsed = parse_midjourney_filename(filename).unwrap();
        let output = parsed.output_filename();

        assert!(output.contains("260ac2ee"));
        assert!(output.contains("_0.png")); // variant preserved
        assert!(!output.contains("johnluke"));
    }

    #[test]
    fn test_invalid_no_uuid() {
        assert!(parse_midjourney_filename("no_uuid_here.png").is_none());
    }

    #[test]
    fn test_invalid_no_extension() {
        assert!(
            parse_midjourney_filename("johnluke_test_260ac2ee-d275-41eb-a135-b11c7c1a8fdd_0")
                .is_none()
        );
    }
}
