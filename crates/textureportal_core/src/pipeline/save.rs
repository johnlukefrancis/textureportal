// Path: crates/textureportal_core/src/pipeline/save.rs
// Description: Deferred save pipeline and timing.

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::config::quality::{ArtifactIntegrityRecord, MaterialMetadataSidecar};
use crate::config::stats::DeriveTimings;
use crate::core::image::{FloatImage, RgbImage};
use crate::io::error::{Result, TexturePortalError};
use crate::io::fs::{
    save_gray_linear, save_gray_linear16, save_json_pretty, save_rgb_linear, save_rgb_srgb,
};
use crate::pipeline::api::OutputPaths;
use crate::pipeline::artifacts::{validate_saved_artifacts, SavedArtifactExpectations};
use crate::pipeline::pipeline::DerivedMaps;
use crate::pipeline::publish::{paths_in_dir, publish_staged_files, stage_dir_for};

pub struct PendingSave {
    input_path: PathBuf,
    paths: OutputPaths,
    maps: DerivedMaps,
    metadata: MaterialMetadataSidecar,
    can_copy_base: bool,
}

impl PendingSave {
    pub(crate) fn new(
        input_path: PathBuf,
        paths: OutputPaths,
        maps: DerivedMaps,
        metadata: MaterialMetadataSidecar,
        can_copy_base: bool,
    ) -> Self {
        Self {
            input_path,
            paths,
            maps,
            metadata,
            can_copy_base,
        }
    }
}

pub fn save_pending(pending: PendingSave) -> Result<DeriveTimings> {
    let PendingSave {
        input_path,
        paths,
        maps,
        mut metadata,
        can_copy_base,
    } = pending;

    let DerivedMaps {
        base_color,
        height,
        normal,
        ao,
        roughness,
        metallic,
        orm,
        ..
    } = maps;

    let stage_dir = stage_dir_for(&paths)?;
    let stage_paths = paths_in_dir(&paths, &stage_dir)?;
    std::fs::create_dir(&stage_dir)?;
    let save_result = (|| {
        let save_start = Instant::now();
        let mut timings = save_outputs_to_paths(
            &input_path,
            &stage_paths,
            &base_color,
            &height,
            &normal,
            &ao,
            &roughness,
            &metallic,
            &orm,
            can_copy_base,
        )?;

        let saved_quality = validate_saved_artifacts(
            &stage_paths,
            SavedArtifactExpectations {
                base_color: &base_color,
                height: &height,
                normal: &normal,
                ao: &ao,
                roughness: &roughness,
                metallic: &metallic,
                orm: &orm,
                effective_intent: &metadata.effective_intent,
            },
        )?;
        metadata.maps = saved_quality.maps.clone();
        metadata.normal = saved_quality.normal.clone();
        metadata.artifact_integrity =
            ArtifactIntegrityRecord::from_quality(&saved_quality, "decoded_saved_artifacts");
        metadata.quality = saved_quality;

        let start = Instant::now();
        save_json_pretty(&stage_paths.metadata, &metadata)?;
        timings.save_metadata_ms = start.elapsed().as_millis() as u64;

        publish_staged_files(&stage_paths, &paths)?;
        timings.save_wall_ms = save_start.elapsed().as_millis() as u64;
        Ok(timings)
    })();
    let cleanup_result = std::fs::remove_dir_all(&stage_dir);

    match (save_result, cleanup_result) {
        (Ok(timings), Ok(())) => Ok(timings),
        (Ok(timings), Err(err)) if err.kind() == std::io::ErrorKind::NotFound => Ok(timings),
        (Ok(_), Err(err)) => Err(TexturePortalError::from(err)),
        (Err(err), _) => Err(err),
    }
}

fn save_outputs_to_paths(
    input_path: &Path,
    paths: &OutputPaths,
    base_color: &RgbImage,
    height: &FloatImage,
    normal: &RgbImage,
    ao: &FloatImage,
    roughness: &FloatImage,
    metallic: &FloatImage,
    orm: &RgbImage,
    can_copy_base: bool,
) -> Result<DeriveTimings> {
    let (base_result, normal_result) = rayon::join(
        || {
            timed_save(|| {
                if can_copy_base {
                    std::fs::copy(input_path, &paths.base_color)
                        .map(|_| ())
                        .map_err(TexturePortalError::from)
                } else {
                    save_rgb_srgb(&paths.base_color, base_color)
                }
            })
        },
        || timed_save(|| save_rgb_linear(&paths.normal, normal)),
    );
    let ((ao_result, roughness_result), (metallic_result, orm_result)) = rayon::join(
        || {
            rayon::join(
                || timed_save(|| save_gray_linear(&paths.ao, ao)),
                || timed_save(|| save_gray_linear(&paths.roughness, roughness)),
            )
        },
        || {
            rayon::join(
                || timed_save(|| save_gray_linear(&paths.metallic, metallic)),
                || timed_save(|| save_rgb_linear(&paths.orm, orm)),
            )
        },
    );
    let save_height_ms = timed_save(|| save_gray_linear16(&paths.height, height))?;

    Ok(DeriveTimings {
        load_ms: 0,
        source_ms: 0,
        structure_ms: 0,
        height_ms: 0,
        normal_ms: 0,
        ao_ms: 0,
        roughness_ms: 0,
        metallic_ms: 0,
        quality_ms: 0,
        pack_ms: 0,
        save_base_ms: base_result?,
        save_normal_ms: normal_result?,
        save_ao_ms: ao_result?,
        save_roughness_ms: roughness_result?,
        save_metallic_ms: metallic_result?,
        save_orm_ms: orm_result?,
        save_height_ms,
        save_metadata_ms: 0,
        save_wall_ms: 0,
        total_ms: 0,
    })
}

fn timed_save(save: impl FnOnce() -> Result<()>) -> Result<u64> {
    let start = Instant::now();
    save()?;
    Ok(start.elapsed().as_millis() as u64)
}

pub fn outputs_exist(paths: &OutputPaths) -> bool {
    paths.base_color.exists()
        && paths.normal.exists()
        && paths.ao.exists()
        && paths.roughness.exists()
        && paths.metallic.exists()
        && paths.orm.exists()
        && paths.height.exists()
        && paths.metadata.exists()
}
