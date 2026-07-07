// Path: crates/textureportal_core/src/filters/scharr_wrap_tests.rs
// Description: Tests for wrapped Scharr gradients.

use super::*;
use crate::core::image::FloatImage;

fn tiled_image(input: &FloatImage, tiles_x: usize, tiles_y: usize) -> FloatImage {
    let width = input.width();
    let height = input.height();
    FloatImage::from_fn(width * tiles_x, height * tiles_y, |x, y| {
        input.get(x % width, y % height)
    })
}

fn reference_gradient_at(image: &FloatImage, x: usize, y: usize) -> (f32, f32) {
    let mut gx = 0.0;
    let mut gy = 0.0;
    for ky in 0..3 {
        for kx in 0..3 {
            let sample = image.get(x + kx - 1, y + ky - 1);
            gx += sample * KX[ky][kx];
            gy += sample * KY[ky][kx];
        }
    }
    let scale = 1.0 / 16.0;
    (gx * scale, gy * scale)
}

#[test]
fn scharr_constant_is_zero() {
    let input = FloatImage::new(9, 7, 2.5);
    let (dx, dy) = scharr_gradients_wrap(&input);
    let max_dx = dx.data().iter().map(|v| v.abs()).fold(0.0_f32, f32::max);
    let max_dy = dy.data().iter().map(|v| v.abs()).fold(0.0_f32, f32::max);
    assert!(max_dx < 1e-6, "dx max {max_dx} too high");
    assert!(max_dy < 1e-6, "dy max {max_dy} too high");
}

#[test]
fn scharr_wrap_preserves_edge_continuity() {
    let input = FloatImage::from_fn(11, 9, |x, y| ((x * 3 + y * 7) % 19) as f32);
    let tiled = tiled_image(&input, 3, 3);
    let (dx, dy) = scharr_gradients_wrap(&input);
    let width = input.width();
    let height = input.height();
    let mut max_delta: f32 = 0.0;

    for y in 0..height {
        for x in 0..width {
            let cx = x + width;
            let cy = y + height;
            let (expected_dx, expected_dy) = reference_gradient_at(&tiled, cx, cy);
            let delta_dx = (dx.get(x, y) - expected_dx).abs();
            let delta_dy = (dy.get(x, y) - expected_dy).abs();
            max_delta = max_delta.max(delta_dx.max(delta_dy));
        }
    }

    assert!(max_delta < 1e-5, "wrap delta {max_delta} too high");
}
