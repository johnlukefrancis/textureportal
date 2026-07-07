// Path: crates/textureportal_core/src/derive/structure_bands.rs
// Description: Physical multi-band structure extraction and slope composition.

use crate::config::detail_fidelity::{DetailBandRecord, DetailFidelityRecord};
use crate::config::effective_intent::EffectiveStructurePolarity;
use crate::config::options::{ComputeBackend, PhysicalTileSpan};
use crate::config::source_suitability::SourceSuitabilityReport;
use crate::core::image::FloatImage;
use crate::derive::structure_band_combine::{
    band_weight, combine_ao_height, combine_height, combine_microsurface, combine_normal_height,
    combine_slopes,
};
use crate::derive::structure_band_evidence::evaluate_band_evidence;
use crate::derive::structure_band_math::{bandpass, mean_slope_energy, normalize_signed, slopes};
use crate::filters::backend_report::BackendUsage;
use crate::filters::scale_space::WrappedScaleSpace;

pub struct PhysicalStructureModel {
    pub relative_height: FloatImage,
    pub normal_height_m: FloatImage,
    pub normal_slope_x: FloatImage,
    pub normal_slope_y: FloatImage,
    pub ao_height_m: FloatImage,
    pub microsurface: FloatImage,
    pub detail_fidelity: DetailFidelityRecord,
}

struct BandSpec {
    name: &'static str,
    min_wavelength_m: f32,
    max_wavelength_m: f32,
    height_fraction: f32,
}

pub(super) struct BandOutput {
    pub(super) relative: FloatImage,
    pub(super) height_m: FloatImage,
    pub(super) slope_x: FloatImage,
    pub(super) slope_y: FloatImage,
    pub(super) height_scale_m: f32,
    pub(super) height_authority: bool,
    pub(super) microsurface_factor: f32,
    pub(super) record: DetailBandRecord,
}

pub fn build_physical_structure_model(
    lum: &FloatImage,
    chroma_mask: &FloatImage,
    lighting_mask: &FloatImage,
    tile_span: PhysicalTileSpan,
    relief_amplitude_m: f32,
    polarity: EffectiveStructurePolarity,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
    suitability: &SourceSuitabilityReport,
    lit_capture: bool,
) -> PhysicalStructureModel {
    let pixel_spacing_x_m = tile_span.x_m / lum.width().max(1) as f32;
    let pixel_spacing_y_m = tile_span.y_m / lum.height().max(1) as f32;
    let min_pixel_m = pixel_spacing_x_m.min(pixel_spacing_y_m).max(1e-7);
    let specs = band_specs(tile_span, min_pixel_m);
    let mut scale_space = WrappedScaleSpace::new(lum, backend, backend_usage);
    let bands: Vec<BandOutput> = specs
        .iter()
        .map(|spec| {
            build_band(
                spec,
                lum,
                chroma_mask,
                lighting_mask,
                &mut scale_space,
                min_pixel_m,
                relief_amplitude_m,
                polarity,
                suitability,
                lit_capture,
                pixel_spacing_x_m,
                pixel_spacing_y_m,
            )
        })
        .collect();

    let relative_height = combine_height(lum.width(), lum.height(), &bands);
    let normal_height_m = combine_normal_height(lum.width(), lum.height(), &bands);
    let normal_slope_x = combine_slopes(lum.width(), lum.height(), &bands, true);
    let normal_slope_y = combine_slopes(lum.width(), lum.height(), &bands, false);
    let ao_height_m = combine_ao_height(lum.width(), lum.height(), &bands);
    let microsurface = combine_microsurface(lum.width(), lum.height(), &bands);
    let detail_fidelity = DetailFidelityRecord {
        status: "evaluated".to_string(),
        normal_map_confidence: suitability.map_confidence("Normal"),
        height_map_confidence: suitability.map_confidence("Height"),
        ao_map_confidence: suitability.map_confidence("AO"),
        roughness_map_confidence: suitability.map_confidence("Roughness"),
        bands: bands.into_iter().map(|band| band.record).collect(),
    };

    PhysicalStructureModel {
        relative_height,
        normal_height_m,
        normal_slope_x,
        normal_slope_y,
        ao_height_m,
        microsurface,
        detail_fidelity,
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn build_physical_structure_model_async(
    lum: &FloatImage,
    chroma_mask: &FloatImage,
    lighting_mask: &FloatImage,
    tile_span: PhysicalTileSpan,
    relief_amplitude_m: f32,
    polarity: EffectiveStructurePolarity,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
    suitability: &SourceSuitabilityReport,
    lit_capture: bool,
) -> PhysicalStructureModel {
    let pixel_spacing_x_m = tile_span.x_m / lum.width().max(1) as f32;
    let pixel_spacing_y_m = tile_span.y_m / lum.height().max(1) as f32;
    let min_pixel_m = pixel_spacing_x_m.min(pixel_spacing_y_m).max(1e-7);
    let specs = band_specs(tile_span, min_pixel_m);
    let mut scale_space = WrappedScaleSpace::new(lum, backend, backend_usage);
    let mut bands = Vec::with_capacity(specs.len());
    for spec in &specs {
        bands.push(
            build_band_async(
                spec,
                lum,
                chroma_mask,
                lighting_mask,
                &mut scale_space,
                min_pixel_m,
                relief_amplitude_m,
                polarity,
                suitability,
                lit_capture,
                pixel_spacing_x_m,
                pixel_spacing_y_m,
            )
            .await,
        );
    }

    let relative_height = combine_height(lum.width(), lum.height(), &bands);
    let normal_height_m = combine_normal_height(lum.width(), lum.height(), &bands);
    let normal_slope_x = combine_slopes(lum.width(), lum.height(), &bands, true);
    let normal_slope_y = combine_slopes(lum.width(), lum.height(), &bands, false);
    let ao_height_m = combine_ao_height(lum.width(), lum.height(), &bands);
    let microsurface = combine_microsurface(lum.width(), lum.height(), &bands);
    let detail_fidelity = DetailFidelityRecord {
        status: "evaluated".to_string(),
        normal_map_confidence: suitability.map_confidence("Normal"),
        height_map_confidence: suitability.map_confidence("Height"),
        ao_map_confidence: suitability.map_confidence("AO"),
        roughness_map_confidence: suitability.map_confidence("Roughness"),
        bands: bands.into_iter().map(|band| band.record).collect(),
    };

    PhysicalStructureModel {
        relative_height,
        normal_height_m,
        normal_slope_x,
        normal_slope_y,
        ao_height_m,
        microsurface,
        detail_fidelity,
    }
}

fn band_specs(tile_span: PhysicalTileSpan, min_pixel_m: f32) -> Vec<BandSpec> {
    let tile_min_m = tile_span.x_m.min(tile_span.y_m).max(min_pixel_m);
    let micro_min = (tile_min_m * 0.006).max(min_pixel_m * 3.0);
    vec![
        BandSpec {
            name: "macro",
            min_wavelength_m: tile_min_m * 0.12,
            max_wavelength_m: tile_min_m * 1.25,
            height_fraction: 0.50,
        },
        BandSpec {
            name: "meso",
            min_wavelength_m: tile_min_m * 0.025,
            max_wavelength_m: tile_min_m * 0.12,
            height_fraction: 0.32,
        },
        BandSpec {
            name: "micro",
            min_wavelength_m: micro_min,
            max_wavelength_m: (tile_min_m * 0.025).max(micro_min * 1.25),
            height_fraction: 0.18,
        },
    ]
}

#[allow(clippy::too_many_arguments)]
fn build_band(
    spec: &BandSpec,
    lum: &FloatImage,
    chroma_mask: &FloatImage,
    lighting_mask: &FloatImage,
    scale_space: &mut WrappedScaleSpace<'_>,
    min_pixel_m: f32,
    relief_amplitude_m: f32,
    polarity: EffectiveStructurePolarity,
    suitability: &SourceSuitabilityReport,
    lit_capture: bool,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
) -> BandOutput {
    let raw = bandpass(
        scale_space,
        lum.width(),
        lum.height(),
        spec.min_wavelength_m,
        spec.max_wavelength_m,
        min_pixel_m,
        spec.name,
    );
    finish_band(
        spec,
        lum,
        chroma_mask,
        lighting_mask,
        raw,
        relief_amplitude_m,
        polarity,
        suitability,
        lit_capture,
        pixel_spacing_x_m,
        pixel_spacing_y_m,
    )
}

#[allow(clippy::too_many_arguments)]
fn finish_band(
    spec: &BandSpec,
    lum: &FloatImage,
    chroma_mask: &FloatImage,
    lighting_mask: &FloatImage,
    raw: FloatImage,
    relief_amplitude_m: f32,
    polarity: EffectiveStructurePolarity,
    suitability: &SourceSuitabilityReport,
    lit_capture: bool,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
) -> BandOutput {
    let probe_relative = normalize_signed(&raw, polarity);
    let evidence_relief_amplitude_m = relief_amplitude_m.max(0.02);
    let probe_height_m = FloatImage::from_par_fn(lum.width(), lum.height(), |x, y| {
        probe_relative.get(x, y) * evidence_relief_amplitude_m * spec.height_fraction
    });
    let (probe_slope_x, probe_slope_y) =
        slopes(&probe_height_m, pixel_spacing_x_m, pixel_spacing_y_m);
    let evidence = evaluate_band_evidence(
        spec.name,
        &raw,
        chroma_mask,
        lighting_mask,
        &probe_slope_x,
        &probe_slope_y,
        suitability,
    );
    let confidence = evidence.confidence;
    let accepted = evidence.accepted;
    let weight = band_weight(confidence, accepted);
    let height_relative = if accepted {
        let normalized = normalize_signed(&raw, polarity);
        FloatImage::from_par_fn(lum.width(), lum.height(), |x, y| {
            normalized.get(x, y)
                * evidence.support.get(x, y).sqrt()
                * (1.0 - lighting_mask.get(x, y) * height_lighting_suppression(spec.name))
                    .clamp(0.0, 1.0)
        })
    } else {
        FloatImage::new(lum.width(), lum.height(), 0.0)
    };
    let normal_relative = if accepted {
        let locally_supported = FloatImage::from_par_fn(lum.width(), lum.height(), |x, y| {
            raw.get(x, y) * evidence.support.get(x, y)
        });
        let normalized = normalize_signed(&locally_supported, polarity);
        FloatImage::from_par_fn(lum.width(), lum.height(), |x, y| {
            normalized.get(x, y)
                * (1.0 - lighting_mask.get(x, y) * physical_lighting_suppression(spec.name))
                    .clamp(0.0, 1.0)
        })
    } else {
        FloatImage::new(lum.width(), lum.height(), 0.0)
    };
    let height_scale_m = relief_amplitude_m * spec.height_fraction * weight;
    let height_m = FloatImage::from_par_fn(lum.width(), lum.height(), |x, y| {
        normal_relative.get(x, y) * height_scale_m
    });
    let (slope_x, slope_y) = slopes(&height_m, pixel_spacing_x_m, pixel_spacing_y_m);
    let slope_energy = mean_slope_energy(&slope_x, &slope_y);
    let record = DetailBandRecord {
        band: spec.name.to_string(),
        wavelength_min_m: spec.min_wavelength_m,
        wavelength_max_m: spec.max_wavelength_m,
        accepted,
        confidence,
        supported_area: evidence.supported_area,
        slope_energy,
        supported_slope_energy: evidence.supported_slope_energy,
        chroma_suppressed_area: evidence.chroma_suppressed_area,
        rejection_reason: (!accepted).then(|| rejection_reason(spec.name, suitability)),
    };
    BandOutput {
        relative: height_relative,
        height_m,
        slope_x,
        slope_y,
        height_scale_m,
        height_authority: !(lit_capture && spec.name == "macro"),
        microsurface_factor: microsurface_factor(spec.name, lit_capture),
        record,
    }
}

#[cfg(target_arch = "wasm32")]
#[allow(clippy::too_many_arguments)]
async fn build_band_async(
    spec: &BandSpec,
    lum: &FloatImage,
    chroma_mask: &FloatImage,
    lighting_mask: &FloatImage,
    scale_space: &mut WrappedScaleSpace<'_>,
    min_pixel_m: f32,
    relief_amplitude_m: f32,
    polarity: EffectiveStructurePolarity,
    suitability: &SourceSuitabilityReport,
    lit_capture: bool,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
) -> BandOutput {
    let raw = crate::derive::structure_band_math::bandpass_async(
        scale_space,
        lum.width(),
        lum.height(),
        spec.min_wavelength_m,
        spec.max_wavelength_m,
        min_pixel_m,
        spec.name,
    )
    .await;
    finish_band(
        spec,
        lum,
        chroma_mask,
        lighting_mask,
        raw,
        relief_amplitude_m,
        polarity,
        suitability,
        lit_capture,
        pixel_spacing_x_m,
        pixel_spacing_y_m,
    )
}

fn microsurface_factor(name: &str, lit_capture: bool) -> f32 {
    match (name, lit_capture) {
        ("micro", true) => 0.10,
        ("micro", false) => 1.0,
        ("meso", true) => 0.42,
        ("meso", false) => 0.35,
        _ => 0.0,
    }
}

fn physical_lighting_suppression(name: &str) -> f32 {
    match name {
        "macro" => 1.0,
        "meso" => 1.0,
        "micro" => 0.10,
        _ => 0.45,
    }
}

fn height_lighting_suppression(name: &str) -> f32 {
    match name {
        "macro" => 1.35,
        "meso" => 1.05,
        "micro" => 0.12,
        _ => 0.75,
    }
}

fn rejection_reason(name: &str, suitability: &SourceSuitabilityReport) -> String {
    match name {
        "micro" => "micro_band_rejected_by_local_support_or_slope_evidence".to_string(),
        "meso" => "meso_band_rejected_by_local_support_or_slope_evidence".to_string(),
        _ => {
            if suitability.metric_confidence("baked_illumination") < 0.38 {
                "macro_band_rejected_by_lighting_source_evidence".to_string()
            } else {
                "macro_band_rejected_by_local_support_or_slope_evidence".to_string()
            }
        }
    }
}
