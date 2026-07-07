// Path: crates/textureportal_core/src/derive/structure_band_math.rs
// Description: Math helpers for physical structure-band extraction.

use crate::config::effective_intent::EffectiveStructurePolarity;
use crate::core::image::FloatImage;
use crate::filters::scale_space::WrappedScaleSpace;
use crate::filters::wrap_index;

pub(super) fn bandpass(
    scale_space: &mut WrappedScaleSpace<'_>,
    width: usize,
    height: usize,
    min_wavelength_m: f32,
    max_wavelength_m: f32,
    min_pixel_m: f32,
    name: &str,
) -> FloatImage {
    let small_sigma = (min_wavelength_m / min_pixel_m / 2.5).max(0.25);
    let large_sigma = (max_wavelength_m / min_pixel_m / 2.5).max(small_sigma + 0.25);
    let small = scale_space.blur(small_sigma, &format!("structure.{name}.small"));
    let large = scale_space.blur(large_sigma, &format!("structure.{name}.large"));
    FloatImage::from_par_fn(width, height, |x, y| small.get(x, y) - large.get(x, y))
}

#[cfg(target_arch = "wasm32")]
pub(super) async fn bandpass_async(
    scale_space: &mut WrappedScaleSpace<'_>,
    width: usize,
    height: usize,
    min_wavelength_m: f32,
    max_wavelength_m: f32,
    min_pixel_m: f32,
    name: &str,
) -> FloatImage {
    let small_sigma = (min_wavelength_m / min_pixel_m / 2.5).max(0.25);
    let large_sigma = (max_wavelength_m / min_pixel_m / 2.5).max(small_sigma + 0.25);
    let small = scale_space
        .blur_async(small_sigma, &format!("structure.{name}.small"))
        .await;
    let large = scale_space
        .blur_async(large_sigma, &format!("structure.{name}.large"))
        .await;
    FloatImage::from_par_fn(width, height, |x, y| small.get(x, y) - large.get(x, y))
}

pub(super) fn slopes(height_m: &FloatImage, px: f32, py: f32) -> (FloatImage, FloatImage) {
    let slope_x = FloatImage::from_par_fn(height_m.width(), height_m.height(), |x, y| {
        let left = height_m.get(wrap_index(x as isize - 1, height_m.width()), y);
        let right = height_m.get(wrap_index(x as isize + 1, height_m.width()), y);
        (right - left) / (2.0 * px.max(1e-7))
    });
    let slope_y = FloatImage::from_par_fn(height_m.width(), height_m.height(), |x, y| {
        let up = height_m.get(x, wrap_index(y as isize - 1, height_m.height()));
        let down = height_m.get(x, wrap_index(y as isize + 1, height_m.height()));
        (down - up) / (2.0 * py.max(1e-7))
    });
    (slope_x, slope_y)
}

pub(super) fn normalize_signed(
    image: &FloatImage,
    polarity: EffectiveStructurePolarity,
) -> FloatImage {
    let mut sorted: Vec<f32> = image
        .data()
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect();
    if sorted.is_empty() {
        return FloatImage::new(image.width(), image.height(), 0.0);
    }
    let p05 = percentile_unsorted(&mut sorted, 0.05);
    let p50 = percentile_unsorted(&mut sorted, 0.50);
    let p95 = percentile_unsorted(&mut sorted, 0.95);
    let robust_half_range = ((p95 - p05) * 0.5).max(0.04);
    let polarity_sign = match polarity {
        EffectiveStructurePolarity::LightIsHigh => 1.0,
        EffectiveStructurePolarity::DarkIsHigh => -1.0,
    };
    FloatImage::from_par_fn(image.width(), image.height(), |x, y| {
        ((image.get(x, y) - p50) / robust_half_range * polarity_sign).clamp(-1.0, 1.0)
    })
}

pub(super) fn mean_slope_energy(slope_x: &FloatImage, slope_y: &FloatImage) -> f32 {
    slope_x
        .data()
        .iter()
        .zip(slope_y.data())
        .map(|(x, y)| (x * x + y * y).sqrt())
        .sum::<f32>()
        / slope_x.data().len().max(1) as f32
}

fn percentile_unsorted(values: &mut [f32], percentile: f32) -> f32 {
    let index = ((values.len().saturating_sub(1)) as f32 * percentile).round() as usize;
    let index = index.min(values.len() - 1);
    let (_, value, _) = values.select_nth_unstable_by(index, |a, b| a.total_cmp(b));
    *value
}
