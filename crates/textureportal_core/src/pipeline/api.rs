// Path: crates/textureportal_core/src/pipeline/api.rs
// Description: Public pipeline API and output naming.

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::config::options::{MaterialSemantics, SurfaceIntent};
use crate::config::quality::{
    ArtifactIntegrityRecord, ConfidenceRecord, MaterialFidelityRecord, MaterialMetadataSidecar,
};
use crate::config::stats::DeriveStats;
use crate::core::image::FloatImage;
use crate::derive::height::HEIGHT_NEUTRAL;
use crate::io::error::{Result, TexturePortalError};
use crate::io::fs::{
    ensure_output_dir, load_gray_linear, load_rgb_linear_with_source, LoadedRgbImage,
};
use crate::pipeline::pipeline::derive_maps_from_loaded;
use crate::pipeline::save::{save_pending, PendingSave};

#[derive(Clone, Debug)]
pub struct OutputPaths {
    pub base_color: PathBuf,
    pub normal: PathBuf,
    pub ao: PathBuf,
    pub roughness: PathBuf,
    pub metallic: PathBuf,
    pub orm: PathBuf,
    pub height: PathBuf,
    pub metadata: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct OutputNaming {
    suffix: Option<String>,
}

impl OutputNaming {
    pub fn new(suffix: Option<String>) -> Self {
        let suffix = suffix
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(sanitize_suffix)
            .filter(|value| !value.is_empty());
        Self { suffix }
    }

    pub fn suffix(&self) -> Option<&str> {
        self.suffix.as_deref()
    }
}

#[derive(Clone, Debug)]
pub struct DeriveOutput {
    pub paths: OutputPaths,
    pub stats: DeriveStats,
}

pub fn derive_pbr_maps(
    input_path: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
    intent: SurfaceIntent,
) -> Result<DeriveOutput> {
    let input_path = input_path.as_ref();
    if !input_path.exists() {
        return Err(TexturePortalError::InvalidInput(format!(
            "input_path does not exist: {}",
            input_path.display()
        )));
    }
    let load_start = Instant::now();
    let loaded = load_rgb_linear_with_source(input_path)?;
    let load_ms = load_start.elapsed().as_millis() as u64;
    let naming = OutputNaming::default();
    let (mut output, pending) = derive_pbr_maps_deferred_from_loaded_with_naming(
        &loaded,
        input_path,
        output_dir.as_ref(),
        intent,
        load_ms,
        &naming,
    )?;
    let save_timings = save_pending(pending)?;
    copy_save_timings(&mut output.stats.timings, save_timings);
    Ok(output)
}

pub fn derive_pbr_maps_deferred(
    input_path: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
    intent: SurfaceIntent,
) -> Result<(DeriveOutput, PendingSave)> {
    let input_path = input_path.as_ref();
    if !input_path.exists() {
        return Err(TexturePortalError::InvalidInput(format!(
            "input_path does not exist: {}",
            input_path.display()
        )));
    }
    let load_start = Instant::now();
    let loaded = load_rgb_linear_with_source(input_path)?;
    let load_ms = load_start.elapsed().as_millis() as u64;
    let naming = OutputNaming::default();
    derive_pbr_maps_deferred_from_loaded_with_naming(
        &loaded,
        input_path,
        output_dir.as_ref(),
        intent,
        load_ms,
        &naming,
    )
}

pub(crate) fn derive_pbr_maps_deferred_from_loaded_with_naming(
    loaded: &LoadedRgbImage,
    input_path: &Path,
    output_dir: &Path,
    intent: SurfaceIntent,
    load_ms: u64,
    naming: &OutputNaming,
) -> Result<(DeriveOutput, PendingSave)> {
    ensure_output_dir(output_dir)?;
    let intent = intent.sanitized();
    let metallic_mask = load_metallic_mask(&intent)?;
    let mut maps =
        derive_maps_from_loaded(&loaded.image, &intent, metallic_mask.as_ref(), load_ms)?;
    maps.timings.load_ms = load_ms;
    let stats = DeriveStats {
        width: maps.base_color.width(),
        height: maps.base_color.height(),
        base_color_preserved: maps.base_color_preserved,
        effective_intent: maps.effective_intent.clone(),
        quality: maps.quality.clone(),
        source_suitability: maps.source_suitability.clone(),
        detail_fidelity: maps.detail_fidelity.clone(),
        timings: maps.timings.clone(),
    };

    let paths = build_output_paths_with_naming(output_dir, naming);
    let metadata = MaterialMetadataSidecar {
        schema: "textureportal_material_metadata_v1".to_string(),
        input_path: input_path.to_string_lossy().to_string(),
        input_identity: input_identity(input_path),
        requested_intent: intent.clone(),
        effective_intent: maps.effective_intent.clone(),
        neutral_height: HEIGHT_NEUTRAL,
        height_relief_amplitude_m: maps.effective_intent.material_profile.relief_amplitude_m,
        normal_convention: "directx".to_string(),
        maps: maps.quality.maps.clone(),
        normal: maps.quality.normal.clone(),
        quality: maps.quality.clone(),
        pre_encode_quality: maps.quality.clone(),
        artifact_integrity: ArtifactIntegrityRecord::from_quality(
            &maps.quality,
            "pre_encode_not_saved",
        ),
        material_fidelity: MaterialFidelityRecord::not_benchmarked(&maps.effective_intent),
        source_suitability: maps.source_suitability.clone(),
        detail_fidelity: maps.detail_fidelity.clone(),
        confidence: ConfidenceRecord::from_effective_intent(&maps.effective_intent),
        timings: maps.timings.clone(),
    };
    let can_copy_base = stats.base_color_preserved && loaded.source_png_rgb8;
    let pending = PendingSave::new(
        input_path.to_path_buf(),
        paths.clone(),
        maps,
        metadata,
        can_copy_base,
    );

    Ok((DeriveOutput { paths, stats }, pending))
}

pub(crate) fn build_output_paths_with_naming(
    output_dir: &Path,
    naming: &OutputNaming,
) -> OutputPaths {
    OutputPaths {
        base_color: output_dir.join(output_filename("BaseColor", "png", naming)),
        normal: output_dir.join(output_filename("Normal", "png", naming)),
        ao: output_dir.join(output_filename("AO", "png", naming)),
        roughness: output_dir.join(output_filename("Roughness", "png", naming)),
        metallic: output_dir.join(output_filename("Metallic", "png", naming)),
        orm: output_dir.join(output_filename("ORM", "png", naming)),
        height: output_dir.join(output_filename("Height", "png", naming)),
        metadata: output_dir.join(output_filename("TexturePortalMaterial", "json", naming)),
    }
}

fn output_filename(base: &str, ext: &str, naming: &OutputNaming) -> String {
    match naming.suffix.as_deref() {
        Some(suffix) => format!("{base}_{suffix}.{ext}"),
        None => format!("{base}.{ext}"),
    }
}

fn sanitize_suffix(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .collect()
}

fn load_metallic_mask(intent: &SurfaceIntent) -> Result<Option<FloatImage>> {
    if intent.material_semantics != MaterialSemantics::Mixed {
        return Ok(None);
    }
    let Some(mask) = &intent.metallic_mask else {
        return Ok(None);
    };
    let mut image = load_gray_linear(Path::new(&mask.path))?;
    if !mask.white_is_metal {
        for value in image.data_mut() {
            *value = 1.0 - *value;
        }
    }
    Ok(Some(image))
}

fn input_identity(path: &Path) -> String {
    match std::fs::metadata(path) {
        Ok(metadata) => format!(
            "len:{} modified:{:?}",
            metadata.len(),
            metadata.modified().ok()
        ),
        Err(_) => "metadata_unavailable".to_string(),
    }
}

fn copy_save_timings(target: &mut crate::DeriveTimings, saved: crate::DeriveTimings) {
    target.save_base_ms = saved.save_base_ms;
    target.save_normal_ms = saved.save_normal_ms;
    target.save_ao_ms = saved.save_ao_ms;
    target.save_roughness_ms = saved.save_roughness_ms;
    target.save_metallic_ms = saved.save_metallic_ms;
    target.save_orm_ms = saved.save_orm_ms;
    target.save_height_ms = saved.save_height_ms;
    target.save_metadata_ms = saved.save_metadata_ms;
    target.save_wall_ms = saved.save_wall_ms;
}
