// Path: crates/textureportal_core/src/derive/height.rs
// Description: Headroom-preserving Height map encoding.

use crate::core::image::FloatImage;

pub const HEIGHT_NEUTRAL: f32 = 0.5;
const HEIGHT_HEADROOM: f32 = 0.44;

pub fn height_from_relative_structure(relative_height: &FloatImage) -> FloatImage {
    FloatImage::from_par_fn(relative_height.width(), relative_height.height(), |x, y| {
        (HEIGHT_NEUTRAL + relative_height.get(x, y).clamp(-1.0, 1.0) * HEIGHT_HEADROOM)
            .clamp(0.0, 1.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_structure_encodes_neutral_height() {
        let structure = FloatImage::new(4, 4, 0.0);
        let height = height_from_relative_structure(&structure);
        assert!(height
            .data()
            .iter()
            .all(|value| (*value - 0.5).abs() < 1e-6));
    }
}
