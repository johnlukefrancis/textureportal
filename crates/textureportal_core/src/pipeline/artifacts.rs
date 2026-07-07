// Path: crates/textureportal_core/src/pipeline/artifacts.rs
// Description: Saved artifact decoding and validation.

use crate::config::effective_intent::EffectiveSurfaceIntent;
use crate::config::quality::{DeriveQuality, QualityVerdict};
use crate::core::image::{FloatImage, RgbImage};
use crate::derive::quality::{self, QualityInputs};
use crate::io::error::{Result, TexturePortalError};
use crate::pipeline::api::OutputPaths;
use crate::pipeline::decoded_artifacts::{
    decode_encoded_artifacts, decode_saved_artifacts, DecodedArtifacts,
};

pub use crate::pipeline::decoded_artifacts::EncodedArtifactSet;

pub struct SavedArtifactExpectations<'a> {
    pub base_color: &'a RgbImage,
    pub height: &'a FloatImage,
    pub normal: &'a RgbImage,
    pub ao: &'a FloatImage,
    pub roughness: &'a FloatImage,
    pub metallic: &'a FloatImage,
    pub orm: &'a RgbImage,
    pub effective_intent: &'a EffectiveSurfaceIntent,
}

pub fn validate_saved_artifacts(
    paths: &OutputPaths,
    expected: SavedArtifactExpectations<'_>,
) -> Result<DeriveQuality> {
    let decoded = decode_saved_artifacts(paths)?;
    validate_decoded_artifacts(&decoded, expected)
}

pub fn validate_encoded_artifacts(
    encoded: EncodedArtifactSet<'_>,
    expected: SavedArtifactExpectations<'_>,
) -> Result<DeriveQuality> {
    let decoded = decode_encoded_artifacts(encoded)?;
    validate_decoded_artifacts(&decoded, expected)
}

fn validate_decoded_artifacts(
    decoded: &DecodedArtifacts,
    expected: SavedArtifactExpectations<'_>,
) -> Result<DeriveQuality> {
    compare_rgb(
        "BaseColor.png",
        &decoded.base_color_linear,
        expected.base_color,
        1.0 / 128.0,
    )?;
    compare_gray(
        "Height.png",
        &decoded.height,
        expected.height,
        1.0 / 65535.0,
    )?;
    compare_rgb("Normal.png", &decoded.normal, expected.normal, 1.0 / 255.0)?;
    compare_gray("AO.png", &decoded.ao, expected.ao, 1.0 / 255.0)?;
    compare_gray(
        "Roughness.png",
        &decoded.roughness,
        expected.roughness,
        1.0 / 255.0,
    )?;
    compare_gray(
        "Metallic.png",
        &decoded.metallic,
        expected.metallic,
        1.0 / 255.0,
    )?;
    compare_rgb("ORM.png", &decoded.orm, expected.orm, 1.0 / 255.0)?;
    validate_orm_channels(
        &decoded.orm,
        &decoded.ao,
        &decoded.roughness,
        &decoded.metallic,
    )?;

    let mut quality = quality::evaluate_quality(QualityInputs {
        base_color: &decoded.base_color_linear,
        height: &decoded.height,
        normal: &decoded.normal,
        ao: &decoded.ao,
        roughness: &decoded.roughness,
        metallic: &decoded.metallic,
        orm: &decoded.orm,
        effective_intent: expected.effective_intent,
    });
    if let Some(base_stats) = quality
        .maps
        .iter_mut()
        .find(|map| map.name == "BaseColor.png")
    {
        *base_stats = quality::rgb_stats("BaseColor.png", &decoded.base_color_srgb, "srgb", 8);
    }
    if quality.verdict == QualityVerdict::Fail {
        return Err(TexturePortalError::InvalidInput(format!(
            "saved artifact quality gate failed: {}",
            quality
                .issues
                .iter()
                .filter(|issue| issue.severity == crate::QualitySeverity::Fail)
                .map(|issue| issue.code.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )));
    }
    Ok(quality)
}

fn compare_gray(
    name: &str,
    actual: &FloatImage,
    expected: &FloatImage,
    tolerance: f32,
) -> Result<()> {
    if actual.width() != expected.width() || actual.height() != expected.height() {
        return Err(TexturePortalError::DimensionMismatch(format!(
            "{name} dimensions {}x{} did not match expected {}x{}",
            actual.width(),
            actual.height(),
            expected.width(),
            expected.height()
        )));
    }
    for (index, (actual, expected)) in actual.data().iter().zip(expected.data()).enumerate() {
        if (actual - expected).abs() > tolerance {
            return Err(TexturePortalError::InvalidInput(format!(
                "{name} saved sample {index} differs from expected by {}",
                (actual - expected).abs()
            )));
        }
    }
    Ok(())
}

fn compare_rgb(name: &str, actual: &RgbImage, expected: &RgbImage, tolerance: f32) -> Result<()> {
    if actual.width() != expected.width() || actual.height() != expected.height() {
        return Err(TexturePortalError::DimensionMismatch(format!(
            "{name} dimensions {}x{} did not match expected {}x{}",
            actual.width(),
            actual.height(),
            expected.width(),
            expected.height()
        )));
    }
    for (index, (actual, expected)) in actual.data().iter().zip(expected.data()).enumerate() {
        if (actual - expected).abs() > tolerance {
            return Err(TexturePortalError::InvalidInput(format!(
                "{name} saved channel {index} differs from expected by {}",
                (actual - expected).abs()
            )));
        }
    }
    Ok(())
}

fn validate_orm_channels(
    orm: &RgbImage,
    ao: &FloatImage,
    roughness: &FloatImage,
    metallic: &FloatImage,
) -> Result<()> {
    let expected_len = ao.width() * ao.height();
    if roughness.width() * roughness.height() != expected_len
        || metallic.width() * metallic.height() != expected_len
        || orm.width() * orm.height() != expected_len
    {
        return Err(TexturePortalError::DimensionMismatch(
            "ORM and scalar maps must share dimensions".into(),
        ));
    }
    for index in 0..expected_len {
        let orm_index = index * 3;
        let actual = [
            quantize_u8(orm.data()[orm_index]),
            quantize_u8(orm.data()[orm_index + 1]),
            quantize_u8(orm.data()[orm_index + 2]),
        ];
        let expected = [
            quantize_u8(ao.data()[index]),
            quantize_u8(roughness.data()[index]),
            quantize_u8(metallic.data()[index]),
        ];
        if actual != expected {
            return Err(TexturePortalError::InvalidInput(format!(
                "ORM.png channel bytes at sample {index} were {actual:?}, expected {expected:?}"
            )));
        }
    }
    Ok(())
}

fn quantize_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
