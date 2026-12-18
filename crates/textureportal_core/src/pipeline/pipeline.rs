use crate::analysis::source::{analyze_source, analyze_source_for_neural, resolve_effective_intent};
use crate::analysis::suitability::evaluate_source_suitability;
use crate::config::detail_fidelity::DetailFidelityRecord;
use crate::config::options::SurfaceIntent;
use crate::config::quality::{DeriveQuality, QualityVerdict};
use crate::config::source_suitability::SourceSuitabilityReport;
use crate::config::stats::DeriveTimings;
use crate::core::image::{FloatImage, RgbImage};
use crate::derive::{ao, height, metallic, normal, quality, roughness, structure};
use crate::filters::backend_report::BackendUsage;
use crate::io::error::{Result, TexturePortalError};
use crate::neural::{self, NeuralAttempt, NEURAL_ALGORITHM_VERSION};
use crate::pack::orm::pack_orm;
use crate::time::Timer;

pub struct DerivedMaps {
    pub base_color: RgbImage,
    pub height: FloatImage,
    pub normal: RgbImage,
    pub ao: FloatImage,
    pub roughness: FloatImage,
    pub metallic: FloatImage,
    pub orm: RgbImage,
    pub effective_intent: crate::EffectiveSurfaceIntent,
    pub quality: DeriveQuality,
    pub source_suitability: SourceSuitabilityReport,
    pub detail_fidelity: DetailFidelityRecord,
    pub base_color_preserved: bool,
    pub timings: DeriveTimings,
}

struct CoreStageOutputs {
    base_color: RgbImage,
    height: FloatImage,
    normal: RgbImage,
    ao: FloatImage,
    roughness: FloatImage,
    detail_fidelity: DetailFidelityRecord,
    base_color_preserved: bool,
    structure_ms: u64,
    height_ms: u64,
    normal_ms: u64,
    ao_ms: u64,
    roughness_ms: u64,
}

pub fn derive_maps_from_base(base_color: &RgbImage, intent: &SurfaceIntent) -> Result<DerivedMaps> {
    derive_maps_from_loaded(base_color, intent, None, 0)
}

pub(crate) fn derive_maps_from_loaded(
    loaded_base: &RgbImage,
    intent: &SurfaceIntent,
    metallic_mask: Option<&FloatImage>,
    load_ms: u64,
) -> Result<DerivedMaps> {
    let total_start = Timer::start();
    let intent = intent.sanitized();
    let requested_backend = intent.compute_backend;
    let mut backend_usage = BackendUsage::new(requested_backend);

    let neural_start = Timer::start();
    let neural_attempt =
        neural::try_derive_neural(loaded_base, &intent, requested_backend, &mut backend_usage)?;
    let (core, effective_intent, source_suitability, source_ms) = match neural_attempt {
        NeuralAttempt::Used {
            outputs,
            provenance,
            warnings,
        } => {
            let structure_ms = neural_start.elapsed_ms();
            let source_start = Timer::start();
            let (analysis, source_mode) = analyze_source_for_neural(loaded_base, &intent);
            let source_suitability =
                evaluate_source_suitability(loaded_base, &analysis, intent.tile_span_m);
            let source_ms = source_start.elapsed_ms();
            let mut effective_intent =
                resolve_effective_intent(&intent, &analysis, source_mode, false);
            effective_intent.algorithm_version = NEURAL_ALGORITHM_VERSION.to_string();
            effective_intent.source_mode = if outputs.base_color_preserved {
                crate::EffectiveSourceMode::Albedo
            } else {
                crate::EffectiveSourceMode::LitCapture
            };
            effective_intent.source_assumptions.extend(provenance);
            effective_intent.warnings.extend(warnings);
            apply_backend_usage(&mut effective_intent, &backend_usage);
            let core = CoreStageOutputs {
                base_color: outputs.base_color,
                height: outputs.height,
                normal: outputs.normal,
                ao: outputs.ao,
                roughness: outputs.roughness,
                detail_fidelity: DetailFidelityRecord {
                    status: NEURAL_ALGORITHM_VERSION.to_string(),
                    normal_map_confidence: source_suitability.map_confidence("Normal") * 0.94,
                    height_map_confidence: source_suitability.map_confidence("Height") * 0.92,
                    ao_map_confidence: source_suitability.map_confidence("AO") * 0.94,
                    roughness_map_confidence: source_suitability.map_confidence("Roughness") * 0.90,
                    bands: Vec::new(),
                },
                base_color_preserved: outputs.base_color_preserved,
                structure_ms,
                height_ms: 0,
                normal_ms: 0,
                ao_ms: 0,
                roughness_ms: 0,
            };
            (core, effective_intent, source_suitability, source_ms)
        }
        NeuralAttempt::Skipped { warning } => {
            let source_start = Timer::start();
            let (analysis, source_mode) =
                analyze_source(loaded_base, &intent, requested_backend, &mut backend_usage);
            let source_suitability =
                evaluate_source_suitability(loaded_base, &analysis, intent.tile_span_m);
            let source_ms = source_start.elapsed_ms();
            let mut effective_intent =
                resolve_effective_intent(&intent, &analysis, source_mode, false);
            if let Some(msg) = warning {
                effective_intent.warnings.push(msg);
            }
            let structure_start = Timer::start();
            let structure = structure::build_structure_model(
                &analysis.base_color,
                matches!(source_mode, crate::EffectiveSourceMode::Albedo)
                    .then_some(&analysis.luminance),
                Some(&analysis.chroma_edge_mask),
                Some(&analysis.broad_lighting_mask),
                intent.tile_span_m,
                intent.relief_amplitude_m,
                effective_intent.structure_polarity,
                requested_backend,
                &mut backend_usage,
                &source_suitability,
                matches!(source_mode, crate::EffectiveSourceMode::LitCapture),
            );
            let structure_ms = structure_start.elapsed_ms();
            apply_backend_usage(&mut effective_intent, &backend_usage);
            let core = derive_algorithmic_maps(
                analysis.base_color,
                source_mode,
                structure,
                &intent,
                &source_suitability,
                structure_ms,
            );
            (core, effective_intent, source_suitability, source_ms)
        }
    };

    finalize_derived_maps(
        core,
        &intent,
        metallic_mask,
        effective_intent,
        source_suitability,
        load_ms,
        source_ms,
        total_start,
    )
}

#[cfg(target_arch = "wasm32")]
pub(crate) async fn derive_maps_from_loaded_async(
    loaded_base: &RgbImage,
    intent: &SurfaceIntent,
    metallic_mask: Option<&FloatImage>,
    load_ms: u64,
) -> Result<DerivedMaps> {
    let total_start = Timer::start();
    let intent = intent.sanitized();
    let requested_backend = intent.compute_backend;
    let mut backend_usage = BackendUsage::new(requested_backend);
    let _ = neural::try_derive_neural(loaded_base, &intent, requested_backend, &mut backend_usage)?;

    let source_start = Timer::start();
    let (analysis, source_mode) = crate::analysis::source::analyze_source_async(
        loaded_base,
        &intent,
        requested_backend,
        &mut backend_usage,
    )
    .await;
    let source_suitability =
        evaluate_source_suitability(loaded_base, &analysis, intent.tile_span_m);
    let source_ms = source_start.elapsed_ms();
    let mut effective_intent = resolve_effective_intent(&intent, &analysis, source_mode, false);

    let structure_start = Timer::start();
    let structure = structure::build_structure_model_async(
        &analysis.base_color,
        matches!(source_mode, crate::EffectiveSourceMode::Albedo).then_some(&analysis.luminance),
        Some(&analysis.chroma_edge_mask),
        Some(&analysis.broad_lighting_mask),
        intent.tile_span_m,
        intent.relief_amplitude_m,
        effective_intent.structure_polarity,
        requested_backend,
        &mut backend_usage,
        &source_suitability,
        matches!(source_mode, crate::EffectiveSourceMode::LitCapture),
    )
    .await;
    let structure_ms = structure_start.elapsed_ms();
    apply_backend_usage(&mut effective_intent, &backend_usage);
    let core = derive_algorithmic_maps(
        analysis.base_color,
        source_mode,
        structure,
        &intent,
        &source_suitability,
        structure_ms,
    );

    finalize_derived_maps(
        core,
        &intent,
        metallic_mask,
        effective_intent,
        source_suitability,
        load_ms,
        source_ms,
        total_start,
    )
}

fn derive_algorithmic_maps(
    base_color: RgbImage,
    source_mode: crate::EffectiveSourceMode,
    structure: structure::StructureModel,
    intent: &SurfaceIntent,
    source_suitability: &SourceSuitabilityReport,
    structure_ms: u64,
) -> CoreStageOutputs {
    let height_start = Timer::start();
    let height_map = height::height_from_relative_structure(&structure.relative_height);
    let height_ms = height_start.elapsed_ms();

    let normal_start = Timer::start();
    let normal_map =
        normal::normal_from_physical_slopes(&structure.normal_slope_x, &structure.normal_slope_y);
    let normal_ms = normal_start.elapsed_ms();

    let ao_start = Timer::start();
    let ao_map = ao::ao_from_physical_height(
        &structure.ao_height_m,
        structure.pixel_spacing_x_m,
        structure.pixel_spacing_y_m,
        intent.ao_distance_m,
    );
    let ao_ms = ao_start.elapsed_ms();

    let roughness_start = Timer::start();
    let roughness_response_radius_m = (intent.tile_span_m.x_m.min(intent.tile_span_m.y_m) * 0.006)
        .max(structure.pixel_spacing_x_m.min(structure.pixel_spacing_y_m) * 2.0);
    let roughness_map = roughness::roughness_from_microsurface_physical_with_confidence(
        &structure.microsurface,
        intent.roughness_prior,
        roughness_response_radius_m,
        structure.pixel_spacing_x_m,
        structure.pixel_spacing_y_m,
        source_suitability.map_confidence("Roughness"),
    );
    let roughness_ms = roughness_start.elapsed_ms();

    CoreStageOutputs {
        base_color,
        height: height_map,
        normal: normal_map,
        ao: ao_map,
        roughness: roughness_map,
        detail_fidelity: structure.detail_fidelity,
        base_color_preserved: matches!(source_mode, crate::EffectiveSourceMode::Albedo),
        structure_ms,
        height_ms,
        normal_ms,
        ao_ms,
        roughness_ms,
    }
}

#[allow(clippy::too_many_arguments)]
fn finalize_derived_maps(
    core: CoreStageOutputs,
    intent: &SurfaceIntent,
    metallic_mask: Option<&FloatImage>,
    effective_intent: crate::EffectiveSurfaceIntent,
    source_suitability: SourceSuitabilityReport,
    load_ms: u64,
    source_ms: u64,
    total_start: Timer,
) -> Result<DerivedMaps> {
    let metallic_start = Timer::start();
    let metallic_map = metallic::metallic_from_semantics(
        core.base_color.width(),
        core.base_color.height(),
        intent.material_semantics,
        metallic_mask,
    )?;
    let metallic_ms = metallic_start.elapsed_ms();

    let pack_start = Timer::start();
    let orm_map = pack_orm(&core.ao, &core.roughness, &metallic_map)?;
    let pack_ms = pack_start.elapsed_ms();

    let quality_start = Timer::start();
    let quality = quality::evaluate_quality(quality::QualityInputs {
        base_color: &core.base_color,
        height: &core.height,
        normal: &core.normal,
        ao: &core.ao,
        roughness: &core.roughness,
        metallic: &metallic_map,
        orm: &orm_map,
        effective_intent: &effective_intent,
    });
    let quality_ms = quality_start.elapsed_ms();
    if quality.verdict == QualityVerdict::Fail {
        return Err(TexturePortalError::InvalidInput(format!(
            "material quality gate failed: {}",
            quality
                .issues
                .iter()
                .filter(|issue| issue.severity == crate::QualitySeverity::Fail)
                .map(|issue| issue.code.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )));
    }

    Ok(DerivedMaps {
        base_color: core.base_color,
        height: core.height,
        normal: core.normal,
        ao: core.ao,
        roughness: core.roughness,
        metallic: metallic_map,
        orm: orm_map,
        effective_intent,
        quality,
        source_suitability,
        detail_fidelity: core.detail_fidelity,
        base_color_preserved: core.base_color_preserved,
        timings: DeriveTimings {
            load_ms,
            source_ms,
            structure_ms: core.structure_ms,
            height_ms: core.height_ms,
            normal_ms: core.normal_ms,
            ao_ms: core.ao_ms,
            roughness_ms: core.roughness_ms,
            metallic_ms,
            quality_ms,
            pack_ms,
            save_base_ms: 0,
            save_normal_ms: 0,
            save_ao_ms: 0,
            save_roughness_ms: 0,
            save_metallic_ms: 0,
            save_orm_ms: 0,
            save_height_ms: 0,
            save_metadata_ms: 0,
            save_wall_ms: 0,
            total_ms: total_start.elapsed_ms(),
        },
    })
}

fn apply_backend_usage(effective_intent: &mut crate::EffectiveSurfaceIntent, usage: &BackendUsage) {
    effective_intent.requested_compute_backend = usage.requested();
    effective_intent.executed_compute_backend = usage.executed();
    effective_intent.compute_backend = usage.executed();
    effective_intent.gpu_accelerated_ops = usage.gpu_accelerated_ops();
    effective_intent.cpu_fallback_ops = usage.cpu_fallback_ops();
    effective_intent.gpu_fallback = usage.gpu_fallback();
    if usage.gpu_fallback() {
        let warning = match (
            usage.requested(),
            effective_intent.gpu_accelerated_ops.is_empty(),
        ) {
            (crate::ComputeBackend::Gpu, true) => "gpu_requested_reference_cpu_fallback",
            (crate::ComputeBackend::Gpu, false) => "gpu_requested_partial_cpu_fallback",
            (crate::ComputeBackend::Auto, true) => "auto_selected_reference_cpu_execution",
            (crate::ComputeBackend::Auto, false) => "auto_selected_hybrid_cpu_execution",
            (crate::ComputeBackend::Cpu, _) => return,
        };
        if !effective_intent
            .warnings
            .iter()
            .any(|existing| existing == warning)
        {
            effective_intent.warnings.push(warning.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_maps_keep_dimensions() {
        let base = RgbImage::from_fn(10, 8, |x, y| {
            let v = ((x * 7 + y * 11) % 13) as f32 / 13.0;
            [v, 1.0 - v, v * 0.5]
        });
        let result = derive_maps_from_base(&base, &SurfaceIntent::default()).expect("derive maps");
        assert_eq!(result.base_color.width(), 10);
        assert_eq!(result.height.height(), 8);
        assert_eq!(result.normal.width(), 10);
        assert_eq!(result.orm.height(), 8);
    }

    #[test]
    fn derived_maps_default_dielectric_is_zero_metallic() {
        let base = RgbImage::new(6, 5, [0.5, 0.45, 0.35]);
        let result = derive_maps_from_base(&base, &SurfaceIntent::default()).expect("derive maps");
        assert!(result.metallic.data().iter().all(|value| *value == 0.0));
    }
}
