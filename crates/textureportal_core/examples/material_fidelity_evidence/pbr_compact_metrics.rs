// Path: crates/textureportal_core/examples/material_fidelity_evidence/pbr_compact_metrics.rs
// Description: Compact before/after PBR corpus quality metrics.

use std::path::Path;

use serde::Serialize;
use textureportal_core::config::stats::DeriveTimings;

use super::pbr_corpus_stats::{Distribution, IndependentMapStats};
use super::pbr_luminance_metrics::{luminance_correlation_split, LuminanceCorrelationSplit};

#[derive(Clone, Serialize)]
pub struct CompactCaseMetrics {
    pub height_endpoint_saturation: HeightEndpointSaturation,
    pub height_luminance_correlation: f64,
    pub height_broad_lighting_leakage: f64,
    pub height_detail_luminance_correlation: f64,
    pub roughness_luminance_correlation: f64,
    pub roughness_broad_lighting_leakage: f64,
    pub roughness_detail_correlation: f64,
    pub height_luminance_split: LuminanceCorrelationSplit,
    pub roughness_luminance_split: LuminanceCorrelationSplit,
    pub normal_tilt_distribution: Distribution,
    pub ao: AoCompactStats,
    pub ao_seam_continuity: SeamContinuity,
    pub sidecar_stat_agreement: SidecarAgreement,
    pub timings_ms_2k: DeriveTimings,
}

#[derive(Clone, Serialize)]
pub struct HeightEndpointSaturation {
    pub hard_min_pct: f64,
    pub hard_max_pct: f64,
    pub headroom_min_pct: f64,
    pub headroom_max_pct: f64,
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Serialize)]
pub struct AoCompactStats {
    pub mean: f64,
    pub stddev: f64,
    pub min: f64,
}

#[derive(Clone, Serialize)]
pub struct SeamContinuity {
    pub edge_mean_abs_delta: f64,
    pub interior_edge_adjacent_mean_abs_delta: f64,
    pub edge_to_interior_ratio: f64,
}

#[derive(Clone, Serialize)]
pub struct SidecarAgreement {
    pub disagreement_count: usize,
}

pub fn compact_metrics(
    input_path: &Path,
    output_dir: &Path,
    independent_stats: &[IndependentMapStats],
    timings: DeriveTimings,
) -> Result<CompactCaseMetrics, Box<dyn std::error::Error>> {
    let luminance = source_luminance(input_path)?;
    let height = gray_map(&output_dir.join("Height.png"))?;
    let roughness = gray_map(&output_dir.join("Roughness.png"))?;
    let ao = gray_map(&output_dir.join("AO.png"))?;
    let height_stats = map_stats(independent_stats, "Height.png")?;
    let ao_stats = map_stats(independent_stats, "AO.png")?;
    let normal_stats = map_stats(independent_stats, "Normal.png")?;
    let height_split = luminance_correlation_split(
        &height,
        &luminance.values,
        luminance.width,
        luminance.height,
    );
    let roughness_split = luminance_correlation_split(
        &roughness,
        &luminance.values,
        luminance.width,
        luminance.height,
    );

    Ok(CompactCaseMetrics {
        height_endpoint_saturation: HeightEndpointSaturation {
            hard_min_pct: height_stats.channels[0].zero_pct,
            hard_max_pct: height_stats.channels[0].full_pct,
            headroom_min_pct: pct_where(&height, |value| value <= 0.0601),
            headroom_max_pct: pct_where(&height, |value| value >= 0.9399),
            min: height_stats.channels[0].min,
            max: height_stats.channels[0].max,
        },
        height_luminance_correlation: height_split.raw_luminance_correlation,
        height_broad_lighting_leakage: height_split.broad_lighting_leakage,
        height_detail_luminance_correlation: height_split.detail_luminance_correlation,
        roughness_luminance_correlation: roughness_split.raw_luminance_correlation,
        roughness_broad_lighting_leakage: roughness_split.broad_lighting_leakage,
        roughness_detail_correlation: roughness_split.detail_luminance_correlation,
        height_luminance_split: height_split,
        roughness_luminance_split: roughness_split,
        normal_tilt_distribution: normal_stats
            .normal_tilt_distribution
            .clone()
            .ok_or("Normal.png missing tilt distribution")?,
        ao: AoCompactStats {
            mean: ao_stats.channels[0].mean,
            stddev: ao_stats
                .ao_distribution
                .as_ref()
                .ok_or("AO.png missing distribution")?
                .stddev,
            min: ao_stats.channels[0].min,
        },
        ao_seam_continuity: seam_continuity(&ao, ao_stats.width as usize, ao_stats.height as usize),
        sidecar_stat_agreement: SidecarAgreement {
            disagreement_count: independent_stats
                .iter()
                .map(|stats| stats.sidecar_disagreements.len())
                .sum(),
        },
        timings_ms_2k: timings,
    })
}

fn map_stats<'a>(
    stats: &'a [IndependentMapStats],
    name: &str,
) -> Result<&'a IndependentMapStats, Box<dyn std::error::Error>> {
    stats
        .iter()
        .find(|stats| stats.map == name)
        .ok_or_else(|| format!("{name} missing from independent stats").into())
}

struct SourceLuminance {
    width: usize,
    height: usize,
    values: Vec<f64>,
}

fn source_luminance(path: &Path) -> Result<SourceLuminance, Box<dyn std::error::Error>> {
    let image = image::open(path)?.to_rgb8();
    let width = image.width() as usize;
    let height = image.height() as usize;
    let values = image
        .pixels()
        .map(|pixel| {
            let r = f64::from(pixel[0]) / 255.0;
            let g = f64::from(pixel[1]) / 255.0;
            let b = f64::from(pixel[2]) / 255.0;
            0.2126 * r + 0.7152 * g + 0.0722 * b
        })
        .collect();
    Ok(SourceLuminance {
        width,
        height,
        values,
    })
}

fn gray_map(path: &Path) -> Result<Vec<f64>, Box<dyn std::error::Error>> {
    let image = image::open(path)?;
    if image.color().bytes_per_pixel() > 1 && matches!(image.color(), image::ColorType::L16) {
        Ok(image
            .to_luma16()
            .pixels()
            .map(|pixel| f64::from(pixel[0]) / f64::from(u16::MAX))
            .collect())
    } else {
        Ok(image
            .to_luma8()
            .pixels()
            .map(|pixel| f64::from(pixel[0]) / 255.0)
            .collect())
    }
}

fn seam_continuity(values: &[f64], width: usize, height: usize) -> SeamContinuity {
    if width * height != values.len() || width < 3 || height < 3 {
        return SeamContinuity {
            edge_mean_abs_delta: 0.0,
            interior_edge_adjacent_mean_abs_delta: 0.0,
            edge_to_interior_ratio: 0.0,
        };
    }
    let vertical = mean_abs_column_delta(values, width, height, 0, width - 1);
    let horizontal = mean_abs_row_delta(values, width, 0, height - 1);
    let interior = (mean_abs_column_delta(values, width, height, 0, 1)
        + mean_abs_column_delta(values, width, height, width - 2, width - 1)
        + mean_abs_row_delta(values, width, 0, 1)
        + mean_abs_row_delta(values, width, height - 2, height - 1))
        * 0.25;
    let edge = (vertical + horizontal) * 0.5;
    SeamContinuity {
        edge_mean_abs_delta: edge,
        interior_edge_adjacent_mean_abs_delta: interior,
        edge_to_interior_ratio: edge / interior.max(1e-9),
    }
}

fn mean_abs_column_delta(values: &[f64], width: usize, height: usize, ax: usize, bx: usize) -> f64 {
    let mut sum = 0.0;
    for y in 0..height {
        sum += (values[y * width + ax] - values[y * width + bx]).abs();
    }
    sum / height.max(1) as f64
}

fn mean_abs_row_delta(values: &[f64], width: usize, ay: usize, by: usize) -> f64 {
    let mut sum = 0.0;
    for x in 0..width {
        sum += (values[ay * width + x] - values[by * width + x]).abs();
    }
    sum / width.max(1) as f64
}

fn pct_where(values: &[f64], pred: impl Fn(f64) -> bool) -> f64 {
    values.iter().filter(|value| pred(**value)).count() as f64 * 100.0 / values.len().max(1) as f64
}
