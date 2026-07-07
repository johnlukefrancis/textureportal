// Path: crates/textureportal_core/src/analysis/lighting.rs
// Description: Local broad-lighting evidence masks for lit-capture analysis.

use crate::core::image::FloatImage;

pub fn broad_lighting_artifact_mask(
    luminance: &FloatImage,
    illumination: &FloatImage,
) -> FloatImage {
    let mut values: Vec<f32> = illumination
        .data()
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect();
    if values.is_empty() {
        return FloatImage::new(luminance.width(), luminance.height(), 0.0);
    }
    let p05 = percentile_unsorted(&mut values, 0.05);
    let p50 = percentile_unsorted(&mut values, 0.50);
    let p95 = percentile_unsorted(&mut values, 0.95);
    let half_range = ((p95 - p05) * 0.5).max(0.04);

    FloatImage::from_par_fn(luminance.width(), luminance.height(), |x, y| {
        let lum = luminance.get(x, y);
        let illum = illumination.get(x, y);
        let broad = smooth01((illum - p50).abs() / half_range);
        let shadow = smooth01((p50 - illum) / half_range);
        let highlight = smooth01((lum - 0.88) / 0.10);
        let clipped_high = smooth01((lum - 0.965) / 0.035);
        let clipped_low = smooth01((0.035 - lum) / 0.035);
        (broad * 0.75)
            .max(shadow * 0.78)
            .max(highlight * 0.86)
            .max(clipped_high)
            .max(clipped_low * 0.72)
            .clamp(0.0, 1.0)
    })
}

pub fn no_broad_lighting_mask(width: usize, height: usize) -> FloatImage {
    FloatImage::new(width, height, 0.0)
}

fn smooth01(value: f32) -> f32 {
    let t = value.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn percentile_unsorted(values: &mut [f32], percentile: f32) -> f32 {
    let index = ((values.len().saturating_sub(1)) as f32 * percentile).round() as usize;
    let index = index.min(values.len() - 1);
    let (_, value, _) = values.select_nth_unstable_by(index, |a, b| a.total_cmp(b));
    *value
}
