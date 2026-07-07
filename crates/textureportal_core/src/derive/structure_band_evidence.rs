// Path: crates/textureportal_core/src/derive/structure_band_evidence.rs
// Description: Local support evidence for physical structure-band extraction.

use crate::config::source_suitability::SourceSuitabilityReport;
use crate::core::image::FloatImage;
use crate::derive::structure_band_math::mean_slope_energy;
use crate::filters::wrapped_moments::local_coherence;

pub(super) struct BandEvidence {
    pub(super) support: FloatImage,
    pub(super) confidence: f32,
    pub(super) accepted: bool,
    pub(super) supported_area: f32,
    pub(super) supported_slope_energy: f32,
    pub(super) chroma_suppressed_area: f32,
}

pub(super) fn evaluate_band_evidence(
    name: &str,
    raw: &FloatImage,
    chroma_mask: &FloatImage,
    lighting_mask: &FloatImage,
    slope_x: &FloatImage,
    slope_y: &FloatImage,
    suitability: &SourceSuitabilityReport,
) -> BandEvidence {
    let local_strength = normalized_strength(raw);
    let local_coherence = coherence(raw, coherence_radius(name));
    let chroma_suppression = chroma_suppression(name);
    let support = FloatImage::from_par_fn(raw.width(), raw.height(), |x, y| {
        let strength = local_strength.get(x, y);
        let coherence = local_coherence.get(x, y).powf(coherence_power(name));
        let unsupported = (1.0 - strength).clamp(0.0, 1.0);
        let pigment_only = chroma_mask.get(x, y) * unsupported * unsupported;
        let lighting = lighting_mask.get(x, y) * lighting_suppression(name);
        (strength
            * coherence
            * (1.0 - pigment_only * chroma_suppression)
            * (1.0 - lighting).clamp(0.0, 1.0))
        .clamp(0.0, 1.0)
    });
    let supported_area = area_above(&support, 0.25);
    let broad_lighting_area = area_above(lighting_mask, 0.5);
    let chroma_suppressed_area = chroma_suppressed_area(chroma_mask, &local_strength);
    let supported_slope_energy = supported_slope_energy(slope_x, slope_y, &support);
    let context_weight = global_context_weight(name, suitability);
    let local_accepted = supported_area >= min_supported_area(name)
        && supported_slope_energy >= min_supported_slope_energy(name)
        && coherence_area(name, &local_coherence) >= min_coherence_area(name)
        && !macro_broad_lighting_only(name, broad_lighting_area, supported_slope_energy);
    let local_confidence = ((supported_area / target_supported_area(name)).min(1.0) * 0.55
        + (supported_slope_energy / target_supported_slope_energy(name)).min(1.0) * 0.45)
        .clamp(0.0, 1.0);
    let accepted =
        local_accepted && local_confidence * context_weight >= min_contextual_confidence(name);
    let confidence = if accepted {
        local_confidence * context_weight
    } else {
        local_confidence * context_weight * 0.35
    };

    BandEvidence {
        support,
        confidence,
        accepted,
        supported_area,
        supported_slope_energy,
        chroma_suppressed_area,
    }
}

fn macro_broad_lighting_only(name: &str, lighting_area: f32, supported_slope_energy: f32) -> bool {
    name == "macro"
        && lighting_area > 0.14
        && supported_slope_energy < min_supported_slope_energy("macro") * 1.25
}

fn normalized_strength(raw: &FloatImage) -> FloatImage {
    let mut values: Vec<f32> = raw
        .data()
        .iter()
        .map(|value| value.abs())
        .filter(|value| value.is_finite())
        .collect();
    if values.is_empty() {
        return FloatImage::new(raw.width(), raw.height(), 0.0);
    }
    let p60 = percentile_unsorted(&mut values, 0.60);
    let p95 = percentile_unsorted(&mut values, 0.95);
    let scale = (p95 - p60).max(p95 * 0.5).max(1e-5);
    FloatImage::from_par_fn(raw.width(), raw.height(), |x, y| {
        ((raw.get(x, y).abs() - p60).max(0.0) / scale).clamp(0.0, 1.0)
    })
}

fn coherence(raw: &FloatImage, radius: isize) -> FloatImage {
    local_coherence(raw, radius.max(1) as usize)
}

fn supported_slope_energy(slope_x: &FloatImage, slope_y: &FloatImage, support: &FloatImage) -> f32 {
    let weighted = FloatImage::from_par_fn(slope_x.width(), slope_x.height(), |x, y| {
        (slope_x.get(x, y).powi(2) + slope_y.get(x, y).powi(2)).sqrt() * support.get(x, y)
    });
    mean_slope_energy(
        &weighted,
        &FloatImage::new(weighted.width(), weighted.height(), 0.0),
    )
}

fn area_above(image: &FloatImage, threshold: f32) -> f32 {
    image
        .data()
        .iter()
        .filter(|value| **value >= threshold)
        .count() as f32
        / image.data().len().max(1) as f32
}

fn chroma_suppressed_area(chroma_mask: &FloatImage, strength: &FloatImage) -> f32 {
    let count = chroma_mask
        .data()
        .iter()
        .zip(strength.data())
        .filter(|(chroma, strength)| **chroma >= 0.45 && **strength < 0.25)
        .count();
    count as f32 / chroma_mask.data().len().max(1) as f32
}

fn global_context_weight(name: &str, suitability: &SourceSuitabilityReport) -> f32 {
    let factors: &[&str] = match name {
        "macro" => &["resolution"],
        "meso" => &[
            "resolution",
            "clipping",
            "highlight_pixels",
            "baked_illumination",
            "blur",
        ],
        "micro" => &[
            "resolution",
            "clipping",
            "unsupported_physical_scale",
            "blur",
            "sensor_noise",
            "compression_ringing",
        ],
        _ => &["resolution", "clipping"],
    };
    let mean = factors
        .iter()
        .map(|kind| suitability.metric_confidence(kind))
        .sum::<f32>()
        / factors.len().max(1) as f32;
    let averaged = (0.35 + mean.clamp(0.0, 1.0) * 0.65).clamp(0.35, 1.0);
    averaged
}

fn coherence_radius(name: &str) -> isize {
    match name {
        "macro" => 4,
        "meso" => 2,
        "micro" => 1,
        _ => 2,
    }
}

fn chroma_suppression(name: &str) -> f32 {
    match name {
        "macro" => 0.45,
        "meso" => 0.65,
        "micro" => 0.8,
        _ => 0.6,
    }
}

fn lighting_suppression(name: &str) -> f32 {
    match name {
        "macro" => 0.90,
        "meso" => 0.80,
        "micro" => 0.18,
        _ => 0.45,
    }
}

fn min_supported_area(name: &str) -> f32 {
    match name {
        "macro" => 0.015,
        "meso" => 0.018,
        "micro" => 0.012,
        _ => 0.02,
    }
}

fn target_supported_area(name: &str) -> f32 {
    match name {
        "macro" => 0.12,
        "meso" => 0.14,
        "micro" => 0.10,
        _ => 0.12,
    }
}

fn min_supported_slope_energy(name: &str) -> f32 {
    match name {
        "macro" => 0.0005,
        "meso" => 0.0085,
        "micro" => 0.034,
        _ => 0.008,
    }
}

fn target_supported_slope_energy(name: &str) -> f32 {
    match name {
        "macro" => 0.035,
        "meso" => 0.045,
        "micro" => 0.055,
        _ => 0.04,
    }
}

fn coherence_area(name: &str, coherence: &FloatImage) -> f32 {
    area_above(coherence, coherence_threshold(name))
}

fn coherence_threshold(name: &str) -> f32 {
    match name {
        "micro" => 0.78,
        "meso" => 0.42,
        "macro" => 0.30,
        _ => 0.4,
    }
}

fn coherence_power(name: &str) -> f32 {
    match name {
        "micro" => 2.0,
        "meso" => 1.35,
        _ => 1.0,
    }
}

fn min_coherence_area(name: &str) -> f32 {
    match name {
        "micro" => 0.18,
        "meso" => 0.12,
        "macro" => 0.04,
        _ => 0.1,
    }
}

fn min_contextual_confidence(name: &str) -> f32 {
    match name {
        "macro" => 0.24,
        "meso" => 0.34,
        "micro" => 0.24,
        _ => 0.34,
    }
}

fn percentile_unsorted(values: &mut [f32], percentile: f32) -> f32 {
    let index = ((values.len().saturating_sub(1)) as f32 * percentile).round() as usize;
    let index = index.min(values.len() - 1);
    let (_, value, _) = values.select_nth_unstable_by(index, |a, b| a.total_cmp(b));
    *value
}
