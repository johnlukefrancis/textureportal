// Path: crates/textureportal_core/src/derive/normal.rs
// Description: Physical-gradient DirectX normal map derivation.

use crate::core::image::{FloatImage, RgbImage};
use crate::filters::wrap_index;

pub fn normal_from_physical_height(
    height_m: &FloatImage,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
) -> RgbImage {
    RgbImage::from_par_fn(height_m.width(), height_m.height(), |x, y| {
        let left = height_m.get(wrap_index(x as isize - 1, height_m.width()), y);
        let right = height_m.get(wrap_index(x as isize + 1, height_m.width()), y);
        let up = height_m.get(x, wrap_index(y as isize - 1, height_m.height()));
        let down = height_m.get(x, wrap_index(y as isize + 1, height_m.height()));
        let dx = (right - left) / (2.0 * pixel_spacing_x_m.max(1e-7));
        let dy = (down - up) / (2.0 * pixel_spacing_y_m.max(1e-7));
        encode_directx_normal(-dx, -dy)
    })
}

pub fn normal_from_physical_slopes(slope_x: &FloatImage, slope_y: &FloatImage) -> RgbImage {
    RgbImage::from_par_fn(slope_x.width(), slope_x.height(), |x, y| {
        encode_directx_normal(-slope_x.get(x, y), -slope_y.get(x, y))
    })
}

pub fn encode_directx_normal(nx: f32, ny_surface: f32) -> [f32; 3] {
    let ny = -ny_surface;
    let nz = 1.0;
    let inv_len = (nx * nx + ny * ny + nz * nz).sqrt().recip();
    let n = [nx * inv_len, ny * inv_len, nz * inv_len];
    [0.5 * (n[0] + 1.0), 0.5 * (n[1] + 1.0), 0.5 * (n[2] + 1.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_physical_height_is_flat_dx() {
        let height = FloatImage::new(8, 6, 0.0);
        let normals = normal_from_physical_height(&height, 0.01, 0.01);
        let center = normals.get(3, 3);
        assert!((center[0] - 0.5).abs() < 1e-6);
        assert!((center[1] - 0.5).abs() < 1e-6);
        assert!((center[2] - 1.0).abs() < 1e-6);
    }
}
