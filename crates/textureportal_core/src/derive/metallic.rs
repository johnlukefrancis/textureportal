// Path: crates/textureportal_core/src/derive/metallic.rs
// Description: Semantic metallic map derivation.

use crate::config::options::MaterialSemantics;
use crate::core::image::FloatImage;
use crate::io::error::{Result, TexturePortalError};

pub fn metallic_from_semantics(
    width: usize,
    height: usize,
    semantics: MaterialSemantics,
    mask: Option<&FloatImage>,
) -> Result<FloatImage> {
    match semantics {
        MaterialSemantics::Dielectric => Ok(FloatImage::new(width, height, 0.0)),
        MaterialSemantics::Conductor => Ok(FloatImage::new(width, height, 1.0)),
        MaterialSemantics::Mixed => {
            let Some(mask) = mask else {
                return Err(TexturePortalError::InvalidInput(
                    "mixed material semantics require an explicit metallic mask".into(),
                ));
            };
            if mask.width() != width || mask.height() != height {
                return Err(TexturePortalError::DimensionMismatch(
                    "metallic mask dimensions must match input".into(),
                ));
            }
            Ok(mask.clone())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dielectric_is_zero() {
        let metallic =
            metallic_from_semantics(4, 3, MaterialSemantics::Dielectric, None).expect("metallic");
        assert!(metallic.data().iter().all(|value| *value == 0.0));
    }
}
