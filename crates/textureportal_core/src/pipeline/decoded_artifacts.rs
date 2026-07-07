// Path: crates/textureportal_core/src/pipeline/decoded_artifacts.rs
// Description: One-pass output decoders for artifact validation.

use std::io::Cursor;

use image::ColorType;
use image::{DynamicImage, ImageReader};

use crate::core::color::srgb_to_linear;
use crate::core::image::{FloatImage, RgbImage};
use crate::io::error::{Result, TexturePortalError};
use crate::pipeline::api::OutputPaths;

pub struct EncodedArtifactSet<'a> {
    pub base_color: &'a [u8],
    pub normal: &'a [u8],
    pub ao: &'a [u8],
    pub roughness: &'a [u8],
    pub metallic: &'a [u8],
    pub orm: &'a [u8],
    pub height: &'a [u8],
}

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
    let base_color = decode_rgb8_file(&paths.base_color, "BaseColor.png", true)?;
    Ok(DecodedArtifacts {
        base_color_linear: base_color.linear,
        base_color_srgb: base_color.byte_domain,
        normal: decode_rgb8_file(&paths.normal, "Normal.png", false)?.linear,
        ao: decode_l8_file(&paths.ao, "AO.png")?,
        roughness: decode_l8_file(&paths.roughness, "Roughness.png")?,
        metallic: decode_l8_file(&paths.metallic, "Metallic.png")?,
        orm: decode_rgb8_file(&paths.orm, "ORM.png", false)?.linear,
        height: decode_l16_file(&paths.height, "Height.png")?,
    })
}

pub fn decode_encoded_artifacts(encoded: EncodedArtifactSet<'_>) -> Result<DecodedArtifacts> {
    let base_color = decode_rgb8_bytes(encoded.base_color, "BaseColor.png", true)?;
    Ok(DecodedArtifacts {
        base_color_linear: base_color.linear,
        base_color_srgb: base_color.byte_domain,
        normal: decode_rgb8_bytes(encoded.normal, "Normal.png", false)?.linear,
        ao: decode_l8_bytes(encoded.ao, "AO.png")?,
        roughness: decode_l8_bytes(encoded.roughness, "Roughness.png")?,
        metallic: decode_l8_bytes(encoded.metallic, "Metallic.png")?,
        orm: decode_rgb8_bytes(encoded.orm, "ORM.png", false)?.linear,
        height: decode_l16_bytes(encoded.height, "Height.png")?,
    })
}

struct DecodedRgb8 {
    linear: RgbImage,
    byte_domain: RgbImage,
}

fn decode_rgb8_file(path: &std::path::Path, name: &str, srgb: bool) -> Result<DecodedRgb8> {
    let decoded = image::open(path)?;
    decode_rgb8_image(decoded, name, srgb)
}

fn decode_rgb8_bytes(bytes: &[u8], name: &str, srgb: bool) -> Result<DecodedRgb8> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let decoded = reader.decode()?;
    decode_rgb8_image(decoded, name, srgb)
}

fn decode_rgb8_image(decoded: DynamicImage, name: &str, srgb: bool) -> Result<DecodedRgb8> {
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

fn decode_l8_file(path: &std::path::Path, name: &str) -> Result<FloatImage> {
    let decoded = image::open(path)?;
    decode_l8_image(decoded, name)
}

fn decode_l8_bytes(bytes: &[u8], name: &str) -> Result<FloatImage> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let decoded = reader.decode()?;
    decode_l8_image(decoded, name)
}

fn decode_l8_image(decoded: DynamicImage, name: &str) -> Result<FloatImage> {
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

fn decode_l16_file(path: &std::path::Path, name: &str) -> Result<FloatImage> {
    let decoded = image::open(path)?;
    decode_l16_image(decoded, name)
}

fn decode_l16_bytes(bytes: &[u8], name: &str) -> Result<FloatImage> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let decoded = reader.decode()?;
    decode_l16_image(decoded, name)
}

fn decode_l16_image(decoded: DynamicImage, name: &str) -> Result<FloatImage> {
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
