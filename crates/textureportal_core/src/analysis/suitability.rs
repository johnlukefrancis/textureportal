// Path: crates/textureportal_core/src/analysis/suitability.rs
// Description: Source extractability evaluation for producer-side PBR fidelity.

use crate::analysis::source::SourceAnalysis;
use crate::analysis::suitability_metrics::{
    block_boundary_ratio, blur_confidence, clipping_confidence, clipping_pct,
    compression_confidence, detail_energy, illumination_confidence, min_dimension,
    noise_confidence, physical_scale_confidence, pigment_confidence, resolution_confidence,
};
use crate::config::options::PhysicalTileSpan;
use crate::config::source_suitability::{
    level_from_confidence, MapSourceSuitability, SourceEvidenceMetric, SourceSuitabilityLevel,
    SourceSuitabilityReport,
};
use crate::core::image::RgbImage;
use crate::derive::structure::luminance;

pub fn evaluate_source_suitability(
    original: &RgbImage,
    analysis: &SourceAnalysis,
    tile_span: PhysicalTileSpan,
) -> SourceSuitabilityReport {
    let lum = luminance(original);
    let resolution = resolution_confidence(original, tile_span);
    let clipping = clipping_confidence(&lum);
    let declared_albedo = analysis
        .assumptions
        .iter()
        .any(|assumption| assumption == "declared_source_albedo");
    let highlights = highlight_confidence(analysis.highlight_pct, declared_albedo);
    let illumination = illumination_confidence(analysis.low_frequency_range, declared_albedo);
    let pigment = pigment_confidence(analysis.chroma_edge_mean);
    let scale = physical_scale_confidence(original, tile_span);
    let detail = detail_energy(&lum);
    let noise = noise_confidence(&lum, detail.high_frequency_mean);
    let blur = blur_confidence(detail.high_frequency_mean, detail.mid_frequency_mean);
    let compression = compression_confidence(&lum);

    let metrics = vec![
        metric("resolution", resolution, min_dimension(original) as f32),
        metric("clipping", clipping, clipping_pct(&lum)),
        metric("highlight_pixels", highlights, analysis.highlight_pct),
        metric(
            "baked_illumination",
            illumination,
            analysis.low_frequency_range,
        ),
        metric("pigment_ambiguity", pigment, analysis.chroma_edge_mean),
        metric(
            "unsupported_physical_scale",
            scale.confidence,
            scale.samples_per_micro,
        ),
        metric("blur", blur, detail.high_frequency_mean),
        metric("sensor_noise", noise, detail.isolated_residual),
        metric(
            "compression_ringing",
            compression,
            block_boundary_ratio(&lum),
        ),
    ];

    let maps = vec![
        map_entry(
            "Height",
            &[
                ("resolution", resolution),
                ("clipping", clipping),
                ("highlight_pixels", highlights),
                ("baked_illumination", illumination),
            ],
        ),
        map_entry(
            "Normal",
            &[
                ("resolution", resolution),
                ("clipping", clipping),
                ("highlight_pixels", highlights),
                ("baked_illumination", illumination),
                ("unsupported_physical_scale", scale.confidence),
                ("blur", blur),
                ("sensor_noise", noise),
                ("compression_ringing", compression),
            ],
        ),
        map_entry(
            "AO",
            &[
                ("resolution", resolution),
                ("clipping", clipping),
                ("highlight_pixels", highlights),
                ("baked_illumination", illumination),
                ("unsupported_physical_scale", scale.confidence),
                ("blur", blur),
            ],
        ),
        map_entry(
            "Roughness",
            &[
                ("resolution", resolution),
                ("clipping", clipping),
                ("sensor_noise", noise),
                ("compression_ringing", compression),
            ],
        ),
    ];
    let overall_confidence = maps
        .iter()
        .map(|entry| entry.confidence)
        .fold(1.0_f32, f32::min);
    let warnings = metrics
        .iter()
        .filter(|entry| entry.level != SourceSuitabilityLevel::Sufficient)
        .map(|entry| entry.kind.clone())
        .collect();

    SourceSuitabilityReport {
        overall: level_from_confidence(overall_confidence),
        maps,
        metrics,
        warnings,
    }
}

fn metric(kind: &str, confidence: f32, value: f32) -> SourceEvidenceMetric {
    SourceEvidenceMetric {
        kind: kind.to_string(),
        level: level_from_confidence(confidence),
        confidence,
        value,
        message: message_for(kind, confidence),
    }
}

fn highlight_confidence(highlight_pct: f32, declared_albedo: bool) -> f32 {
    if declared_albedo {
        1.0
    } else {
        (1.0 - highlight_pct / 8.0).clamp(0.0, 1.0)
    }
}

fn map_entry(map: &str, evidence: &[(&str, f32)]) -> MapSourceSuitability {
    let confidence = evidence
        .iter()
        .map(|(_, confidence)| *confidence)
        .fold(1.0_f32, f32::min);
    MapSourceSuitability {
        map: map.to_string(),
        level: level_from_confidence(confidence),
        confidence,
        evidence: evidence
            .iter()
            .filter(|(_, confidence)| *confidence < 0.72)
            .map(|(kind, _)| (*kind).to_string())
            .collect(),
    }
}

fn message_for(kind: &str, confidence: f32) -> String {
    let suffix = if confidence >= 0.72 {
        "supports extraction"
    } else if confidence >= 0.38 {
        "limits extraction confidence"
    } else {
        "insufficient for unconditional material fidelity"
    };
    format!("{kind} {suffix}")
}
