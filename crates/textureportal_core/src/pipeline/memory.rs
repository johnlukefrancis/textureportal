// Path: crates/textureportal_core/src/pipeline/memory.rs
// Description: In-memory derive artifacts for browser/WASM surfaces.

use serde::{Deserialize, Serialize};

use crate::config::options::{MaterialSemantics, SurfaceIntent};
use crate::config::quality::{
    ArtifactIntegrityRecord, ConfidenceRecord, MaterialFidelityRecord, MaterialMetadataSidecar,
};
use crate::config::stats::DeriveStats;
use crate::core::image::FloatImage;
use crate::derive::height::HEIGHT_NEUTRAL;
use crate::io::error::{Result, TexturePortalError};
#[cfg(not(target_arch = "wasm32"))]
use crate::io::fs::load_gray_linear;
use crate::io::fs::{
    encode_gray_linear16_png, encode_gray_linear_png, encode_rgb_linear_png, encode_rgb_srgb_png,
    load_rgb_linear_from_memory,
};
use crate::pipeline::artifacts::{
    validate_encoded_artifacts, EncodedArtifactSet, SavedArtifactExpectations,
};
use crate::pipeline::pipeline::{derive_maps_from_loaded, DerivedMaps};
use crate::time::Timer;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryArtifact {
    pub name: String,
    pub media_type: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryDeriveOutput {
    pub artifacts: Vec<MemoryArtifact>,
    pub metadata: MaterialMetadataSidecar,
    pub stats: DeriveStats,
    pub surface_intent: SurfaceIntent,
    pub duration_ms: u64,
}

pub fn derive_pbr_maps_memory(
    input_name: &str,
    input_bytes: &[u8],
    intent: SurfaceIntent,
) -> Result<MemoryDeriveOutput> {
    let start = Timer::start();
    let load_start = Timer::start();
    let loaded = load_rgb_linear_from_memory(input_bytes)?;
    let load_ms = load_start.elapsed_ms();
    let intent = intent.sanitized();
    let metallic_mask = load_metallic_mask(&intent)?;
    let mut maps =
        derive_maps_from_loaded(&loaded.image, &intent, metallic_mask.as_ref(), load_ms)?;
    maps.timings.load_ms = load_ms;
    build_memory_output(input_name, input_bytes.len(), intent, maps, start)
}

#[cfg(target_arch = "wasm32")]
pub async fn derive_pbr_maps_memory_async(
    input_name: &str,
    input_bytes: &[u8],
    intent: SurfaceIntent,
) -> Result<MemoryDeriveOutput> {
    let start = Timer::start();
    let load_start = Timer::start();
    let loaded = load_rgb_linear_from_memory(input_bytes)?;
    let load_ms = load_start.elapsed_ms();
    let intent = intent.sanitized();
    let metallic_mask = load_metallic_mask(&intent)?;
    let mut maps = crate::pipeline::pipeline::derive_maps_from_loaded_async(
        &loaded.image,
        &intent,
        metallic_mask.as_ref(),
        load_ms,
    )
    .await?;
    maps.timings.load_ms = load_ms;
    build_memory_output(input_name, input_bytes.len(), intent, maps, start)
}

fn build_memory_output(
    input_name: &str,
    input_len: usize,
    intent: SurfaceIntent,
    maps: DerivedMaps,
    start: Timer,
) -> Result<MemoryDeriveOutput> {
    let pre_encode_quality = maps.quality.clone();
    let base_color_bytes = encode_rgb_srgb_png(&maps.base_color)?;
    let normal_bytes = encode_rgb_linear_png(&maps.normal)?;
    let ao_bytes = encode_gray_linear_png(&maps.ao)?;
    let roughness_bytes = encode_gray_linear_png(&maps.roughness)?;
    let metallic_bytes = encode_gray_linear_png(&maps.metallic)?;
    let orm_bytes = encode_rgb_linear_png(&maps.orm)?;
    let height_bytes = encode_gray_linear16_png(&maps.height)?;
    let artifact_quality = validate_encoded_artifacts(
        EncodedArtifactSet {
            base_color: &base_color_bytes,
            normal: &normal_bytes,
            ao: &ao_bytes,
            roughness: &roughness_bytes,
            metallic: &metallic_bytes,
            orm: &orm_bytes,
            height: &height_bytes,
        },
        SavedArtifactExpectations {
            base_color: &maps.base_color,
            height: &maps.height,
            normal: &maps.normal,
            ao: &maps.ao,
            roughness: &maps.roughness,
            metallic: &maps.metallic,
            orm: &maps.orm,
            effective_intent: &maps.effective_intent,
        },
    )?;
    let stats = DeriveStats {
        width: maps.base_color.width(),
        height: maps.base_color.height(),
        base_color_preserved: maps.base_color_preserved,
        effective_intent: maps.effective_intent.clone(),
        quality: artifact_quality.clone(),
        source_suitability: maps.source_suitability.clone(),
        detail_fidelity: maps.detail_fidelity.clone(),
        timings: maps.timings.clone(),
    };

    let metadata = MaterialMetadataSidecar {
        schema: "textureportal_material_metadata_v1".to_string(),
        input_path: input_name.to_string(),
        input_identity: format!("memory_len:{input_len}"),
        requested_intent: intent.clone(),
        effective_intent: maps.effective_intent.clone(),
        neutral_height: HEIGHT_NEUTRAL,
        height_relief_amplitude_m: maps.effective_intent.material_profile.relief_amplitude_m,
        normal_convention: "directx".to_string(),
        maps: artifact_quality.maps.clone(),
        normal: artifact_quality.normal.clone(),
        quality: artifact_quality.clone(),
        pre_encode_quality,
        artifact_integrity: ArtifactIntegrityRecord::from_quality(
            &artifact_quality,
            "decoded_in_memory_artifacts",
        ),
        material_fidelity: MaterialFidelityRecord::not_benchmarked(&maps.effective_intent),
        source_suitability: maps.source_suitability.clone(),
        detail_fidelity: maps.detail_fidelity.clone(),
        confidence: ConfidenceRecord::from_effective_intent(&maps.effective_intent),
        timings: maps.timings.clone(),
    };
    let metadata_bytes = serde_json::to_vec_pretty(&metadata).map_err(|err| {
        TexturePortalError::InvalidInput(format!("metadata encode failed: {err}"))
    })?;

    let artifacts = vec![
        png_artifact("BaseColor.png", base_color_bytes),
        png_artifact("Normal.png", normal_bytes),
        png_artifact("AO.png", ao_bytes),
        png_artifact("Roughness.png", roughness_bytes),
        png_artifact("Metallic.png", metallic_bytes),
        png_artifact("ORM.png", orm_bytes),
        png_artifact("Height.png", height_bytes),
        MemoryArtifact {
            name: "TexturePortalMaterial.json".to_string(),
            media_type: "application/json".to_string(),
            bytes: metadata_bytes,
        },
    ];

    Ok(MemoryDeriveOutput {
        artifacts,
        metadata,
        stats,
        surface_intent: intent,
        duration_ms: start.elapsed_ms(),
    })
}

fn png_artifact(name: &str, bytes: Vec<u8>) -> MemoryArtifact {
    MemoryArtifact {
        name: name.to_string(),
        media_type: "image/png".to_string(),
        bytes,
    }
}

fn load_metallic_mask(intent: &SurfaceIntent) -> Result<Option<FloatImage>> {
    if intent.material_semantics != MaterialSemantics::Mixed {
        return Ok(None);
    }
    let Some(mask) = &intent.metallic_mask else {
        return Ok(None);
    };
    #[cfg(target_arch = "wasm32")]
    {
        let _ = mask;
        return Err(TexturePortalError::InvalidInput(
            "metallic mask files are local-only in the browser build".to_string(),
        ));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut image = load_gray_linear(std::path::Path::new(&mask.path))?;
        if !mask.white_is_metal {
            for value in image.data_mut() {
                *value = 1.0 - *value;
            }
        }
        Ok(Some(image))
    }
}
