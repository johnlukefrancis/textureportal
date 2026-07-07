// Path: crates/textureportal_core/src/analysis/suitability_metrics.rs
// Description: Source suitability signal metrics for PBR extraction.

use crate::config::options::PhysicalTileSpan;
use crate::core::image::{FloatImage, RgbImage};
use crate::filters::wrap_index;

pub(super) struct DetailEnergy {
    pub high_frequency_mean: f32,
    pub mid_frequency_mean: f32,
    pub isolated_residual: f32,
}

pub(super) struct ScaleEvidence {
    pub confidence: f32,
    pub samples_per_micro: f32,
}

pub(super) fn resolution_confidence(image: &RgbImage, tile_span: PhysicalTileSpan) -> f32 {
    let min_dim = min_dimension(image) as f32;
    let pixels_score = ((min_dim - 64.0) / 192.0).clamp(0.0, 1.0);
    let pixel_spacing = tile_span.x_m.min(tile_span.y_m) / min_dim.max(1.0);
    let spacing_score =
        ((tile_span.x_m.min(tile_span.y_m) * 0.02 / pixel_spacing) / 4.0).clamp(0.0, 1.0);
    (pixels_score * 0.65 + spacing_score * 0.35).clamp(0.0, 1.0)
}

pub(super) fn physical_scale_confidence(
    image: &RgbImage,
    tile_span: PhysicalTileSpan,
) -> ScaleEvidence {
    let min_dim = min_dimension(image).max(1) as f32;
    let min_tile = tile_span.x_m.min(tile_span.y_m).max(1e-6);
    let min_pixel = min_tile / min_dim;
    let micro_wavelength = (min_tile * 0.006).max(min_pixel * 3.0);
    let samples = micro_wavelength / min_pixel;
    ScaleEvidence {
        confidence: ((samples - 2.0) / 1.5).clamp(0.0, 1.0),
        samples_per_micro: samples,
    }
}

pub(super) fn clipping_confidence(lum: &FloatImage) -> f32 {
    (1.0 - clipping_pct(lum) / 12.0).clamp(0.0, 1.0)
}

pub(super) fn illumination_confidence(low_frequency_range: f32, declared_albedo: bool) -> f32 {
    let tolerant_range = if declared_albedo { 0.32 } else { 0.015 };
    let penalty_span = if declared_albedo { 0.48 } else { 0.18 };
    (1.0 - ((low_frequency_range - tolerant_range).max(0.0) / penalty_span)).clamp(0.0, 1.0)
}

pub(super) fn pigment_confidence(chroma_edge_mean: f32) -> f32 {
    (1.0 - chroma_edge_mean / 0.18).clamp(0.0, 1.0)
}

pub(super) fn noise_confidence(lum: &FloatImage, high_frequency_mean: f32) -> f32 {
    let noise_ratio = isolated_residual(lum) / high_frequency_mean.max(1e-4);
    (1.0 - noise_ratio / 0.45).clamp(0.0, 1.0)
}

pub(super) fn blur_confidence(high_frequency_mean: f32, mid_frequency_mean: f32) -> f32 {
    let ratio = high_frequency_mean / mid_frequency_mean.max(1e-4);
    let ratio_score = ((ratio - 0.08) / 0.42).clamp(0.0, 1.0);
    let absolute_score = (high_frequency_mean / 0.004).clamp(0.0, 1.0);
    ratio_score.max(absolute_score)
}

pub(super) fn compression_confidence(lum: &FloatImage) -> f32 {
    (1.0 - ((block_boundary_ratio(lum) - 1.25).max(0.0) / 1.25)).clamp(0.0, 1.0)
}

pub(super) fn detail_energy(lum: &FloatImage) -> DetailEnergy {
    DetailEnergy {
        high_frequency_mean: local_residual(lum, 1),
        mid_frequency_mean: local_residual(lum, 4),
        isolated_residual: isolated_residual(lum),
    }
}

pub(super) fn block_boundary_ratio(image: &FloatImage) -> f32 {
    let mut boundary = 0.0;
    let mut boundary_count = 0usize;
    let mut interior = 0.0;
    let mut interior_count = 0usize;
    for y in 0..image.height() {
        for x in 1..image.width() {
            let diff = (image.get(x, y) - image.get(x - 1, y)).abs();
            if x % 8 == 0 {
                boundary += diff;
                boundary_count += 1;
            } else {
                interior += diff;
                interior_count += 1;
            }
        }
    }
    let boundary_mean = boundary / boundary_count.max(1) as f32;
    let interior_mean = interior / interior_count.max(1) as f32;
    boundary_mean / interior_mean.max(1e-5)
}

pub(super) fn clipping_pct(lum: &FloatImage) -> f32 {
    let clipped = lum
        .data()
        .iter()
        .filter(|value| **value <= 0.02 || **value >= 0.98)
        .count();
    clipped as f32 * 100.0 / lum.data().len().max(1) as f32
}

pub(super) fn min_dimension(image: &RgbImage) -> usize {
    image.width().min(image.height())
}

fn local_residual(image: &FloatImage, radius: isize) -> f32 {
    let mut total = 0.0;
    for y in 0..image.height() {
        for x in 0..image.width() {
            let left = image.get(wrap_index(x as isize - radius, image.width()), y);
            let right = image.get(wrap_index(x as isize + radius, image.width()), y);
            let up = image.get(x, wrap_index(y as isize - radius, image.height()));
            let down = image.get(x, wrap_index(y as isize + radius, image.height()));
            total += (image.get(x, y) - (left + right + up + down) * 0.25).abs();
        }
    }
    total / image.data().len().max(1) as f32
}

fn isolated_residual(image: &FloatImage) -> f32 {
    let high = local_residual(image, 1);
    let adjacent = local_residual(image, 2).max(1e-4);
    (high - adjacent * 0.65).max(0.0)
}
