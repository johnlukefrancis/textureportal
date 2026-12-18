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
        let dy_down = (down - up) / (2.0 * pixel_spacing_y_m.max(1e-7));
        encode_directx_normal(-dx, dy_down)
    })
}

pub fn normal_from_physical_slopes(slope_x: &FloatImage, slope_y: &FloatImage) -> RgbImage {
    RgbImage::from_par_fn(slope_x.width(), slope_x.height(), |x, y| {
        encode_directx_normal(-slope_x.get(x, y), slope_y.get(x, y))
    })
}

pub fn encode_directx_normal(nx: f32, ny_opengl_up: f32) -> [f32; 3] {
    let ny = -ny_opengl_up;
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

    #[test]
    fn y_ramp_rising_downward_encodes_negative_directx_green() {
        let spacing = 0.01;
        let slope = 0.25;
        let height = FloatImage::from_fn(8, 64, |_, y| y as f32 * spacing * slope);
        let normals = normal_from_physical_height(&height, spacing, spacing);
        let center = normals.get(4, 32);
        let inv_len = (slope * slope + 1.0f32).sqrt().recip();
        let expected_g = 0.5 * (-slope * inv_len + 1.0);
        assert!((center[0] - 0.5).abs() < 1e-5);
        assert!((center[1] - expected_g).abs() < 1e-5);
        assert!(center[1] < 0.5);
    }

    #[test]
    fn raised_bump_has_directx_green_polarity() {
        let size = 33usize;
        let c = 16.0f32;
        let height = FloatImage::from_fn(size, size, |x, y| {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            0.05 * (-(dx * dx + dy * dy) / 32.0).exp()
        });
        let normals = normal_from_physical_height(&height, 0.01, 0.01);
        assert!(normals.get(16, 12)[1] < 0.45);
        assert!(normals.get(16, 20)[1] > 0.55);
        assert!(normals.get(12, 16)[0] < 0.45);
        assert!(normals.get(20, 16)[0] > 0.55);
    }
}
