// Path: crates/textureportal_core/src/filters/scharr_backend.rs
// Description: Scharr gradient dispatcher for CPU/GPU.

use crate::config::options::ComputeBackend;
use crate::core::image::FloatImage;
use crate::filters::backend_report::FilterResult;
use crate::filters::scharr_wrap::scharr_gradients_wrap;
use crate::gpu;

pub fn scharr_gradients(input: &FloatImage, backend: ComputeBackend) -> (FloatImage, FloatImage) {
    let result = scharr_gradients_reported(input, backend);
    result.output
}

pub fn scharr_gradients_reported(
    input: &FloatImage,
    backend: ComputeBackend,
) -> FilterResult<(FloatImage, FloatImage)> {
    let backend = gpu::resolved_backend(backend);
    if backend == ComputeBackend::Gpu {
        if let Some(result) = gpu::scharr_gradients_wrap_gpu(input) {
            return FilterResult {
                output: result,
                executed: ComputeBackend::Gpu,
            };
        }
    }
    FilterResult {
        output: scharr_gradients_wrap(input),
        executed: ComputeBackend::Cpu,
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn scharr_gradients_reported_async(
    input: &FloatImage,
    backend: ComputeBackend,
) -> FilterResult<(FloatImage, FloatImage)> {
    let backend = gpu::resolved_backend_async(backend).await;
    if backend == ComputeBackend::Gpu {
        if let Some(result) = gpu::scharr_gradients_wrap_gpu_async(input).await {
            return FilterResult {
                output: result,
                executed: ComputeBackend::Gpu,
            };
        }
    }
    FilterResult {
        output: scharr_gradients_wrap(input),
        executed: ComputeBackend::Cpu,
    }
}
