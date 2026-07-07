// Path: crates/textureportal_core/src/filters/physical_blur.rs
// Description: Resolution-safe wrapped blur for physical scale bands.

use rayon::prelude::*;

use crate::config::options::ComputeBackend;
use crate::core::image::FloatImage;
use crate::filters::backend_report::BackendUsage;
use crate::filters::gaussian_backend::gaussian_blur_reported;
use crate::filters::wrap_index;

const DIRECT_GAUSSIAN_MAX_SIGMA_PX: f32 = 16.0;

pub fn scale_blur(
    input: &FloatImage,
    sigma_px: f32,
    backend: ComputeBackend,
    op: &str,
    usage: &mut BackendUsage,
) -> FloatImage {
    if sigma_px <= DIRECT_GAUSSIAN_MAX_SIGMA_PX {
        let result = gaussian_blur_reported(input, sigma_px.max(0.25), backend);
        usage.record(op, result.executed);
        return result.output;
    }
    usage.record(op, ComputeBackend::Cpu);
    let radius = sigma_px.ceil().max(1.0) as usize;
    let first = box_blur_wrap(input, radius);
    let second = box_blur_wrap(&first, radius);
    box_blur_wrap(&second, radius)
}

#[cfg(target_arch = "wasm32")]
pub async fn scale_blur_async(
    input: &FloatImage,
    sigma_px: f32,
    backend: ComputeBackend,
    op: &str,
    usage: &mut BackendUsage,
) -> FloatImage {
    if sigma_px <= DIRECT_GAUSSIAN_MAX_SIGMA_PX {
        let result = crate::filters::gaussian_backend::gaussian_blur_reported_async(
            input,
            sigma_px.max(0.25),
            backend,
        )
        .await;
        usage.record(op, result.executed);
        return result.output;
    }
    usage.record(op, ComputeBackend::Cpu);
    let radius = sigma_px.ceil().max(1.0) as usize;
    let first = box_blur_wrap(input, radius);
    let second = box_blur_wrap(&first, radius);
    box_blur_wrap(&second, radius)
}

pub(crate) fn box_blur_wrap(input: &FloatImage, radius: usize) -> FloatImage {
    let temp = box_blur_horizontal(input, radius);
    box_blur_vertical(&temp, radius)
}

fn box_blur_horizontal(input: &FloatImage, radius: usize) -> FloatImage {
    let width = input.width();
    let height = input.height();
    let window = (radius * 2 + 1) as f32;
    let mut output = FloatImage::new(width, height, 0.0);
    output
        .data_mut()
        .par_chunks_mut(width)
        .enumerate()
        .for_each(|(y, row)| {
            let src = &input.data()[y * width..(y + 1) * width];
            let mut sum = 0.0;
            for offset in 0..=(radius * 2) {
                let sample_x = wrap_index(offset as isize - radius as isize, width);
                sum += src[sample_x];
            }
            for (x, value) in row.iter_mut().enumerate() {
                *value = sum / window;
                let remove_x = wrap_index(x as isize - radius as isize, width);
                let add_x = wrap_index(x as isize + radius as isize + 1, width);
                sum += src[add_x] - src[remove_x];
            }
        });
    output
}

fn box_blur_vertical(input: &FloatImage, radius: usize) -> FloatImage {
    let width = input.width();
    let height = input.height();
    let window = (radius * 2 + 1) as f32;
    let columns: Vec<Vec<f32>> = (0..width)
        .into_par_iter()
        .map(|x| {
            let mut column = vec![0.0; height];
            let mut sum = 0.0;
            for offset in 0..=(radius * 2) {
                let sample_y = wrap_index(offset as isize - radius as isize, height);
                sum += input.data()[sample_y * width + x];
            }
            for (y, value) in column.iter_mut().enumerate() {
                *value = sum / window;
                let remove_y = wrap_index(y as isize - radius as isize, height);
                let add_y = wrap_index(y as isize + radius as isize + 1, height);
                sum += input.data()[add_y * width + x] - input.data()[remove_y * width + x];
            }
            column
        })
        .collect();
    let mut output = FloatImage::new(width, height, 0.0);
    for (x, column) in columns.iter().enumerate() {
        for (y, value) in column.iter().enumerate() {
            output.set(x, y, *value);
        }
    }
    output
}
