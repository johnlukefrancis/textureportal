// Path: crates/textureportal_core/src/filters/scharr_wrap.rs
// Description: Wrapped-edge Scharr gradient implementation.

use crate::core::image::FloatImage;
use crate::filters::wrap_index;
use rayon::prelude::*;

const KX: [[f32; 3]; 3] = [[-3.0, 0.0, 3.0], [-10.0, 0.0, 10.0], [-3.0, 0.0, 3.0]];
const KY: [[f32; 3]; 3] = [[-3.0, -10.0, -3.0], [0.0, 0.0, 0.0], [3.0, 10.0, 3.0]];

pub fn scharr_gradients_wrap(input: &FloatImage) -> (FloatImage, FloatImage) {
    let width = input.width();
    let height = input.height();
    let mut dx = FloatImage::new(width, height, 0.0);
    let mut dy = FloatImage::new(width, height, 0.0);
    let scale = 1.0 / 16.0;
    let input_data = input.data();

    // Parallelize per-row only; keep per-pixel accumulation sequential for determinism.
    dx.data_mut()
        .par_chunks_mut(width)
        .zip(dy.data_mut().par_chunks_mut(width))
        .enumerate()
        .for_each(|(y, (dx_row, dy_row))| {
            for x in 0..width {
                let mut gx = 0.0;
                let mut gy = 0.0;
                for ky in 0..3 {
                    for kx in 0..3 {
                        let sx = wrap_index(x as isize + kx as isize - 1, width);
                        let sy = wrap_index(y as isize + ky as isize - 1, height);
                        let sample = input_data[sy * width + sx];
                        gx += sample * KX[ky][kx];
                        gy += sample * KY[ky][kx];
                    }
                }
                dx_row[x] = gx * scale;
                dy_row[x] = gy * scale;
            }
        });

    (dx, dy)
}

#[cfg(test)]
#[path = "scharr_wrap_tests.rs"]
mod tests;
