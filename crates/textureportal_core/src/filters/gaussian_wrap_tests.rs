// Path: crates/textureportal_core/src/filters/gaussian_wrap_tests.rs
// Description: Tests for wrapped Gaussian blur.

use super::*;
use crate::core::image::FloatImage;

fn tiled_image(input: &FloatImage, tiles_x: usize, tiles_y: usize) -> FloatImage {
    let width = input.width();
    let height = input.height();
    FloatImage::from_fn(width * tiles_x, height * tiles_y, |x, y| {
        input.get(x % width, y % height)
    })
}

fn reference_gaussian_at(tiled: &FloatImage, x: usize, y: usize, kernel: &[f32]) -> f32 {
    let radius = (kernel.len() as isize - 1) / 2;
    let mut acc = 0.0;
    for (ky, wy) in kernel.iter().enumerate() {
        for (kx, wx) in kernel.iter().enumerate() {
            let sx = (x as isize + kx as isize - radius) as usize;
            let sy = (y as isize + ky as isize - radius) as usize;
            acc += tiled.get(sx, sy) * wx * wy;
        }
    }
    acc
}

#[test]
fn gaussian_kernel_is_normalized() {
    let kernel = gaussian_kernel_1d(1.6);
    let sum: f32 = kernel.iter().sum();
    assert!((sum - 1.0).abs() < 1e-5);
}

#[test]
fn gaussian_blur_wrap_matches_tiled_reference() {
    let input = FloatImage::from_fn(11, 9, |x, y| ((x * 5 + y * 3) % 17) as f32);
    let sigma = 1.2;
    let kernel = gaussian_kernel_1d(sigma);
    let radius = (kernel.len() as isize - 1) / 2;
    assert!(
        input.width() as isize > radius && input.height() as isize > radius,
        "input too small for radius"
    );

    let tiled = tiled_image(&input, 3, 3);
    let output = gaussian_blur_wrap(&input, sigma);
    let offset_x = input.width();
    let offset_y = input.height();
    let mut max_delta: f32 = 0.0;

    for y in 0..input.height() {
        for x in 0..input.width() {
            let expected = reference_gaussian_at(&tiled, offset_x + x, offset_y + y, &kernel);
            let delta = (output.get(x, y) - expected).abs();
            max_delta = max_delta.max(delta);
        }
    }

    assert!(max_delta < 1e-5, "wrap delta {max_delta} too high");
}
