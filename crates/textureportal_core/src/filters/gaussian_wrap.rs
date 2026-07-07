// Path: crates/textureportal_core/src/filters/gaussian_wrap.rs
// Description: Wrapped-edge Gaussian blur implementation.

use crate::core::image::FloatImage;
use crate::filters::wrap_index;
use rayon::prelude::*;

pub fn gaussian_kernel_1d(sigma: f32) -> Vec<f32> {
    assert!(sigma > 0.0, "sigma must be > 0");
    let radius = (sigma * 3.0).ceil().max(1.0) as isize;
    let two_sigma_sq = 2.0 * sigma * sigma;
    let mut kernel = Vec::with_capacity((radius * 2 + 1) as usize);
    let mut sum = 0.0;

    for i in -radius..=radius {
        let value = (-(i * i) as f32 / two_sigma_sq).exp();
        kernel.push(value);
        sum += value;
    }

    for value in &mut kernel {
        *value /= sum;
    }

    kernel
}

pub struct GaussianBlurWorkspace {
    temp: FloatImage,
}

impl GaussianBlurWorkspace {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            temp: FloatImage::new(width, height, 0.0),
        }
    }

    fn ensure_size(&mut self, width: usize, height: usize) {
        if self.temp.width() != width || self.temp.height() != height {
            self.temp = FloatImage::new(width, height, 0.0);
        }
    }
}

pub fn gaussian_blur_wrap(input: &FloatImage, sigma: f32) -> FloatImage {
    let mut workspace = GaussianBlurWorkspace::new(input.width(), input.height());
    gaussian_blur_wrap_with_workspace(input, sigma, &mut workspace)
}

pub fn gaussian_blur_wrap_with_workspace(
    input: &FloatImage,
    sigma: f32,
    workspace: &mut GaussianBlurWorkspace,
) -> FloatImage {
    let kernel = gaussian_kernel_1d(sigma);
    let radius = (kernel.len() as isize - 1) / 2;
    let width = input.width();
    let height = input.height();

    workspace.ensure_size(width, height);
    let temp = &mut workspace.temp;
    let input_data = input.data();
    // Parallelize per-row only; keep per-pixel accumulation sequential for determinism.
    temp.data_mut()
        .par_chunks_mut(width)
        .enumerate()
        .for_each(|(y, row)| {
            let row_offset = y * width;
            for (x, value) in row.iter_mut().enumerate() {
                let mut acc = 0.0;
                for (i, weight) in kernel.iter().enumerate() {
                    let dx = i as isize - radius;
                    let sx = wrap_index(x as isize + dx, width);
                    acc += input_data[row_offset + sx] * weight;
                }
                *value = acc;
            }
        });

    let mut output = FloatImage::new(width, height, 0.0);
    let temp_data = temp.data();
    output
        .data_mut()
        .par_chunks_mut(width)
        .enumerate()
        .for_each(|(y, row)| {
            for (x, value) in row.iter_mut().enumerate() {
                let mut acc = 0.0;
                for (i, weight) in kernel.iter().enumerate() {
                    let dy = i as isize - radius;
                    let sy = wrap_index(y as isize + dy, height);
                    acc += temp_data[sy * width + x] * weight;
                }
                *value = acc;
            }
        });

    output
}

#[cfg(test)]
#[path = "gaussian_wrap_tests.rs"]
mod tests;
