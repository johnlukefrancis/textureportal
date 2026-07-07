// Path: crates/textureportal_core/src/filters/wrapped_moments.rs
// Description: Linear-time wrapped local moment filters.

use crate::core::image::FloatImage;
use crate::filters::physical_blur::box_blur_wrap;

pub fn local_coherence(raw: &FloatImage, radius: usize) -> FloatImage {
    let signed = box_blur_wrap(raw, radius);
    let absolute_input =
        FloatImage::from_par_fn(raw.width(), raw.height(), |x, y| raw.get(x, y).abs());
    let absolute = box_blur_wrap(&absolute_input, radius);
    FloatImage::from_par_fn(raw.width(), raw.height(), |x, y| {
        (signed.get(x, y).abs() / absolute.get(x, y).max(1e-6)).clamp(0.0, 1.0)
    })
}

pub fn local_standard_deviation(input: &FloatImage, radius: usize) -> FloatImage {
    let mean = box_blur_wrap(input, radius);
    let squared = FloatImage::from_par_fn(input.width(), input.height(), |x, y| {
        let value = input.get(x, y);
        value * value
    });
    let mean_squared = box_blur_wrap(&squared, radius);
    FloatImage::from_par_fn(input.width(), input.height(), |x, y| {
        let variance = mean_squared.get(x, y) - mean.get(x, y).powi(2);
        variance.max(0.0).sqrt()
    })
}
