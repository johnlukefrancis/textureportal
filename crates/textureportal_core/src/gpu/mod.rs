// Path: crates/textureportal_core/src/gpu/mod.rs
// Description: GPU module exports.

mod blur;
mod blur_pipeline;
mod blur_shader;
mod context;
mod scharr;
mod scharr_pipeline;
mod scharr_shader;

use crate::config::options::ComputeBackend;
use crate::core::image::FloatImage;

pub fn adapter_info() -> Option<wgpu::AdapterInfo> {
    context::get_initialized().map(|ctx| ctx.adapter_info().clone())
}

pub fn is_available() -> bool {
    context::get().is_some()
}

pub fn resolved_backend(requested: ComputeBackend) -> ComputeBackend {
    match requested {
        ComputeBackend::Auto => {
            if is_available() {
                ComputeBackend::Gpu
            } else {
                ComputeBackend::Cpu
            }
        }
        other => other,
    }
}

pub fn gaussian_blur_wrap_gpu(input: &FloatImage, sigma: f32) -> Option<FloatImage> {
    let ctx = context::get()?;
    blur::gaussian_blur(ctx, input, sigma).ok()
}

pub fn scharr_gradients_wrap_gpu(input: &FloatImage) -> Option<(FloatImage, FloatImage)> {
    let ctx = context::get()?;
    scharr::scharr_gradients(ctx, input).ok()
}
