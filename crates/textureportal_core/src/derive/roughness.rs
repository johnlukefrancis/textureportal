use crate::config::options::RoughnessPrior;
use crate::core::image::FloatImage;
use crate::filters::physical_blur::box_blur_wrap;

pub fn roughness_from_microsurface(micro: &FloatImage, prior: RoughnessPrior) -> FloatImage {
    roughness_from_microsurface_physical(micro, prior, 0.01, 0.005, 0.005)
}

pub fn roughness_from_microsurface_physical(
    micro: &FloatImage,
    prior: RoughnessPrior,
    response_radius_m: f32,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
) -> FloatImage {
    roughness_from_microsurface_physical_with_confidence(
        micro,
        prior,
        response_radius_m,
        pixel_spacing_x_m,
        pixel_spacing_y_m,
        1.0,
    )
}

pub fn roughness_from_microsurface_physical_with_confidence(
    micro: &FloatImage,
    prior: RoughnessPrior,
    response_radius_m: f32,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
    source_roughness_confidence: f32,
) -> FloatImage {
    let source_confidence = source_roughness_confidence.clamp(0.0, 1.0);
    let detail = microsurface_detail(
        micro,
        response_radius_m,
        pixel_spacing_x_m,
        pixel_spacing_y_m,
        source_confidence,
    );
    let evidence = detail_evidence(&detail);
    if evidence.p95 <= 0.004 || evidence.active_area < 0.018 || prior.variation <= 0.001 {
        return FloatImage::new(
            micro.width(),
            micro.height(),
            prior.baseline.clamp(0.02, 1.0),
        );
    }
    let scale = evidence.p90.max(evidence.mean * 2.5).max(1e-5);
    let response_mean = detail
        .data()
        .iter()
        .map(|value| smooth_response(*value / scale))
        .sum::<f32>()
        / detail.data().len().max(1) as f32;
    let confidence = ((evidence.active_area / 0.12).min(1.0) * 0.45
        + ((evidence.p95 - 0.004) / 0.035).clamp(0.0, 1.0) * 0.55)
        .clamp(0.25, 1.0);
    let source_variation_scale = (0.38 + source_confidence * 0.62).clamp(0.38, 1.0);
    let variation = prior.variation * confidence * source_variation_scale;
    FloatImage::from_par_fn(micro.width(), micro.height(), |x, y| {
        let response = smooth_response(detail.get(x, y) / scale);
        let centered = response - response_mean;
        (prior.baseline + centered * variation).clamp(0.02, 1.0)
    })
}

struct DetailEvidence {
    mean: f32,
    p90: f32,
    p95: f32,
    active_area: f32,
}

fn detail_evidence(detail: &FloatImage) -> DetailEvidence {
    let mut values: Vec<f32> = detail
        .data()
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect();
    if values.is_empty() {
        return DetailEvidence {
            mean: 0.0,
            p90: 0.0,
            p95: 0.0,
            active_area: 0.0,
        };
    }
    let mean = values.iter().sum::<f32>() / values.len().max(1) as f32;
    let p90 = percentile_unsorted(&mut values, 0.90);
    let p95 = percentile_unsorted(&mut values, 0.95);
    let active_threshold = (p95 * 0.2).max(0.003);
    let active_area = values
        .iter()
        .filter(|value| **value >= active_threshold)
        .count() as f32
        / values.len().max(1) as f32;
    DetailEvidence {
        mean,
        p90,
        p95,
        active_area,
    }
}

fn smooth_response(value: f32) -> f32 {
    let t = value.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn percentile_unsorted(values: &mut [f32], percentile: f32) -> f32 {
    let index = ((values.len().saturating_sub(1)) as f32 * percentile).round() as usize;
    let index = index.min(values.len() - 1);
    let (_, value, _) = values.select_nth_unstable_by(index, |a, b| a.total_cmp(b));
    *value
}

fn microsurface_detail(
    micro: &FloatImage,
    response_radius_m: f32,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
    source_confidence: f32,
) -> FloatImage {
    let min_spacing = pixel_spacing_x_m.min(pixel_spacing_y_m).max(1e-6);
    let radius = (response_radius_m / min_spacing).round().clamp(1.0, 16.0) as usize;
    let local_mean = box_blur_wrap(micro, radius);
    let sq_diff = FloatImage::from_par_fn(micro.width(), micro.height(), |x, y| {
        let d = micro.get(x, y) - local_mean.get(x, y);
        d * d
    });
    let local_var = box_blur_wrap(&sq_diff, radius);
    let detail = FloatImage::from_par_fn(micro.width(), micro.height(), |x, y| {
        let mean_energy = local_mean.get(x, y).max(0.0);
        let local_rms = local_var.get(x, y).max(0.0).sqrt();
        mean_energy * 0.65 + local_rms * 0.85
    });
    let smooth_radius = if source_confidence < 0.38 {
        radius.clamp(2, 10)
    } else {
        (radius / 2).clamp(1, 4)
    };
    box_blur_wrap(&detail, smooth_radius)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_input_returns_profile_baseline() {
        let micro = FloatImage::new(8, 8, 0.0);
        let roughness = roughness_from_microsurface(
            &micro,
            RoughnessPrior {
                baseline: 0.72,
                variation: 0.2,
            },
        );
        for value in roughness.data() {
            assert!((*value - 0.72).abs() < 1e-6);
        }
    }
}
