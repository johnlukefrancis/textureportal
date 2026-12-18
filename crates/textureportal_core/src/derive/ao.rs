use crate::core::image::FloatImage;
use crate::filters::wrap_index;

const MAX_AO_SOLVE_DIM: usize = 512;

const DIRS: [(f32, f32); 16] = [
    (1.0, 0.0),
    (-1.0, 0.0),
    (0.0, 1.0),
    (0.0, -1.0),
    (0.70710677, 0.70710677),
    (-0.70710677, 0.70710677),
    (0.70710677, -0.70710677),
    (-0.70710677, -0.70710677),
    (0.9238795, 0.38268343),
    (-0.9238795, 0.38268343),
    (0.9238795, -0.38268343),
    (-0.9238795, -0.38268343),
    (0.38268343, 0.9238795),
    (-0.38268343, 0.9238795),
    (0.38268343, -0.9238795),
    (-0.38268343, -0.9238795),
];

pub fn ao_from_physical_height(
    height_m: &FloatImage,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
    ao_distance_m: f32,
) -> FloatImage {
    let max_dim = height_m.width().max(height_m.height());
    if max_dim > MAX_AO_SOLVE_DIM {
        let scale = max_dim.div_ceil(MAX_AO_SOLVE_DIM);
        let low = downsample_average_wrap(height_m, scale);
        let low_ao = ao_from_physical_height_sampled(
            &low,
            pixel_spacing_x_m * scale as f32,
            pixel_spacing_y_m * scale as f32,
            ao_distance_m,
        );
        return upsample_bilinear_wrap(&low_ao, height_m.width(), height_m.height());
    }
    ao_from_physical_height_sampled(
        height_m,
        pixel_spacing_x_m,
        pixel_spacing_y_m,
        ao_distance_m,
    )
}

fn ao_from_physical_height_sampled(
    height_m: &FloatImage,
    pixel_spacing_x_m: f32,
    pixel_spacing_y_m: f32,
    ao_distance_m: f32,
) -> FloatImage {
    let min_spacing = pixel_spacing_x_m.min(pixel_spacing_y_m).max(1e-6);
    let max_dist = ao_distance_m.max(min_spacing);
    let radius_px = (max_dist / min_spacing).round().max(1.0) as isize;
    let steps = radial_steps(radius_px);
    FloatImage::from_par_fn(height_m.width(), height_m.height(), |x, y| {
        let h = height_m.get(x, y);
        let mut sin_sum = 0.0f32;
        for (ux, uy) in DIRS {
            let mut max_sin = 0.0f32;
            for step in &steps {
                let s = *step as f32;
                let ox = (ux * s).round() as isize;
                let oy = (uy * s).round() as isize;
                if ox == 0 && oy == 0 {
                    continue;
                }
                let sx = wrap_index(x as isize + ox, height_m.width());
                let sy = wrap_index(y as isize + oy, height_m.height());
                let dist_x = ox as f32 * pixel_spacing_x_m;
                let dist_y = oy as f32 * pixel_spacing_y_m;
                let distance = (dist_x * dist_x + dist_y * dist_y).sqrt().max(min_spacing);
                if distance > max_dist * 1.15 {
                    continue;
                }
                let rise = (height_m.get(sx, sy) - h).max(0.0);
                let sin_h = rise / (distance * distance + rise * rise).sqrt();
                let u = (distance / max_dist).clamp(0.0, 1.0);
                let falloff = 1.0 - u * u;
                let weighted = sin_h * falloff;
                if weighted > max_sin {
                    max_sin = weighted;
                }
            }
            sin_sum += max_sin;
        }
        let occ = sin_sum / DIRS.len() as f32;
        (1.0 - occ * 0.92).clamp(0.18, 1.0)
    })
}

fn downsample_average_wrap(image: &FloatImage, scale: usize) -> FloatImage {
    let width = image.width().div_ceil(scale).max(1);
    let height = image.height().div_ceil(scale).max(1);
    FloatImage::from_par_fn(width, height, |x, y| {
        let mut sum = 0.0;
        for yy in 0..scale {
            for xx in 0..scale {
                let sx = (x * scale + xx) % image.width();
                let sy = (y * scale + yy) % image.height();
                sum += image.get(sx, sy);
            }
        }
        sum / (scale * scale) as f32
    })
}

fn upsample_bilinear_wrap(image: &FloatImage, width: usize, height: usize) -> FloatImage {
    FloatImage::from_par_fn(width, height, |x, y| {
        let src_x = (x as f32 + 0.5) * image.width() as f32 / width.max(1) as f32 - 0.5;
        let src_y = (y as f32 + 0.5) * image.height() as f32 / height.max(1) as f32 - 0.5;
        let x0 = src_x.floor() as isize;
        let y0 = src_y.floor() as isize;
        let x1 = x0 + 1;
        let y1 = y0 + 1;
        let tx = src_x - x0 as f32;
        let ty = src_y - y0 as f32;
        let top = lerp(
            image.get(
                wrap_index(x0, image.width()),
                wrap_index(y0, image.height()),
            ),
            image.get(
                wrap_index(x1, image.width()),
                wrap_index(y0, image.height()),
            ),
            tx,
        );
        let bottom = lerp(
            image.get(
                wrap_index(x0, image.width()),
                wrap_index(y1, image.height()),
            ),
            image.get(
                wrap_index(x1, image.width()),
                wrap_index(y1, image.height()),
            ),
            tx,
        );
        lerp(top, bottom, ty)
    })
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn radial_steps(radius_px: isize) -> Vec<isize> {
    const MAX_RADIAL_SAMPLES: isize = 32;
    let sample_count = radius_px.min(MAX_RADIAL_SAMPLES).max(1);
    let mut steps = Vec::with_capacity(sample_count as usize);
    let mut last = 0;
    for i in 1..=sample_count {
        let step = if radius_px <= sample_count {
            i
        } else {
            ((i as f32 / sample_count as f32) * radius_px as f32).round() as isize
        }
        .clamp(1, radius_px);
        if step != last {
            steps.push(step);
            last = step;
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_ao_is_one() {
        let height = FloatImage::new(16, 16, 0.0);
        let ao = ao_from_physical_height(&height, 0.01, 0.01, 0.05);
        assert!(ao.data().iter().all(|value| (*value - 1.0).abs() < 1e-6));
    }
}
