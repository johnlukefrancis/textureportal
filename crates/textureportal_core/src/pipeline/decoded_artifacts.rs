// Path: crates/textureportal_core/src/pipeline/decoded_artifacts.rs
// Description: One-pass staged output decoders for artifact validation.

use image::ColorType;

use crate::core::color::srgb_to_linear;
use crate::core::image::{FloatImage, RgbImage};
use crate::io::error::{Result, TexturePortalError};
use crate::pipeline::api::OutputPaths;

pub struct DecodedArtifacts {
    pub base_color_linear: RgbImage,
    pub base_color_srgb: RgbImage,
    pub normal: RgbImage,
    pub ao: FloatImage,
    pub roughness: FloatImage,
    pub metallic: FloatImage,
    pub orm: RgbImage,
    pub height: FloatImage,
}

pub fn decode_saved_artifacts(paths: &OutputPaths) -> Result<DecodedArtifacts> {
    let base_color = decode_rgb8(&paths.base_color, "BaseColor.png", true)?;
    Ok(DecodedArtifacts {
        base_color_linear: base_color.linear,
        base_color_srgb: base_color.byte_domain,
        normal: decode_rgb8(&paths.normal, "Normal.png", false)?.linear,
        ao: decode_l8(&paths.ao, "AO.png")?,
        roughness: decode_l8(&paths.roughness, "Roughness.png")?,
        metallic: decode_l8(&paths.metallic, "Metallic.png")?,
        orm: decode_rgb8(&paths.orm, "ORM.png", false)?.linear,
        height: decode_l16(&paths.height, "Height.png")?,
    })
}

struct DecodedRgb8 {
    linear: RgbImage,
    byte_domain: RgbImage,
}

fn decode_rgb8(path: &std::path::Path, name: &str, srgb: bool) -> Result<DecodedRgb8> {
    let decoded = image::open(path)?;
    require_color(decoded.color(), ColorType::Rgb8, name)?;
    let rgb = decoded.to_rgb8();
    let width = rgb.width() as usize;
    let height = rgb.height() as usize;
    let mut linear = Vec::with_capacity(width * height * 3);
    let mut byte_domain = Vec::with_capacity(width * height * 3);
    for value in rgb.as_raw() {
        let unit = f32::from(*value) / 255.0;
        byte_domain.push(unit);
        linear.push(if srgb { srgb_to_linear(unit) } else { unit });
    }
    Ok(DecodedRgb8 {
        linear: RgbImage::from_vec(width, height, linear)?,
        byte_domain: RgbImage::from_vec(width, height, byte_domain)?,
    })
}

fn decode_l8(path: &std::path::Path, name: &str) -> Result<FloatImage> {
    let decoded = image::open(path)?;
    require_color(decoded.color(), ColorType::L8, name)?;
    let gray = decoded.to_luma8();
    let width = gray.width() as usize;
    let height = gray.height() as usize;
    let data = gray
        .as_raw()
        .iter()
        .map(|value| f32::from(*value) / 255.0)
        .collect();
    FloatImage::from_vec(width, height, data)
}

fn decode_l16(path: &std::path::Path, name: &str) -> Result<FloatImage> {
    let decoded = image::open(path)?;
    require_color(decoded.color(), ColorType::L16, name)?;
    let gray = decoded.to_luma16();
    let width = gray.width() as usize;
    let height = gray.height() as usize;
    let data = gray
        .as_raw()
        .iter()
        .map(|value| f32::from(*value) / f32::from(u16::MAX))
        .collect();
    FloatImage::from_vec(width, height, data)
}

fn require_color(actual: ColorType, expected: ColorType, name: &str) -> Result<()> {
    if actual != expected {
        return Err(TexturePortalError::InvalidInput(format!(
            "{name} saved as {actual:?}, expected {expected:?}"
        )));
    }
    Ok(())
}
