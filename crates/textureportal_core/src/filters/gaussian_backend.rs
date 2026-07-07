// Path: crates/textureportal_core/src/filters/gaussian_backend.rs
// Description: Gaussian blur dispatcher for CPU/GPU.

use crate::config::options::ComputeBackend;
use crate::core::image::FloatImage;
use crate::filters::backend_report::FilterResult;
use crate::filters::gaussian_wrap::gaussian_blur_wrap;
use crate::gpu;

pub fn gaussian_blur(input: &FloatImage, sigma: f32, backend: ComputeBackend) -> FloatImage {
    gaussian_blur_reported(input, sigma, backend).output
}

pub fn gaussian_blur_reported(
    input: &FloatImage,
    sigma: f32,
    backend: ComputeBackend,
) -> FilterResult<FloatImage> {
    let backend = gpu::resolved_backend(backend);
    if backend == ComputeBackend::Gpu {
        if let Some(result) = gpu::gaussian_blur_wrap_gpu(input, sigma) {
            return FilterResult {
                output: result,
                executed: ComputeBackend::Gpu,
            };
        }
    }
    FilterResult {
        output: gaussian_blur_wrap(input, sigma),
        executed: ComputeBackend::Cpu,
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn gaussian_blur_reported_async(
    input: &FloatImage,
    sigma: f32,
    backend: ComputeBackend,
) -> FilterResult<FloatImage> {
    let backend = gpu::resolved_backend_async(backend).await;
    if backend == ComputeBackend::Gpu {
        if let Some(result) = gpu::gaussian_blur_wrap_gpu_async(input, sigma).await {
            return FilterResult {
                output: result,
                executed: ComputeBackend::Gpu,
            };
        }
    }
    FilterResult {
        output: gaussian_blur_wrap(input, sigma),
        executed: ComputeBackend::Cpu,
    }
}
