// Path: crates/textureportal_core/src/gpu/mod.rs
// Description: GPU module exports.

mod blur;
mod blur_pipeline;
mod blur_shader;
mod context;
mod image_buffer;
mod resample;
mod resample_pipeline;
mod resample_shader;
mod scale_space;
mod scharr;
mod scharr_pipeline;
mod scharr_shader;

use crate::config::options::ComputeBackend;
use crate::core::image::FloatImage;

pub fn adapter_info() -> Option<wgpu::AdapterInfo> {
    context::get_initialized().map(|ctx| ctx.adapter_info().clone())
}

#[cfg(target_arch = "wasm32")]
pub async fn runtime_diagnostics_async() -> crate::runtime_info::GpuRuntimeDiagnostics {
    let webgpu_api_present = webgpu_api_present();
    let context_initialized = context::get_initialized().is_some();
    if !webgpu_api_present {
        return crate::runtime_info::GpuRuntimeDiagnostics {
            webgpu_api_present,
            context_initialized,
            context_available: false,
            adapter: None,
            failure_reason: Some(
                "navigator.gpu is unavailable in this browser context".to_string(),
            ),
        };
    }

    match context::get_owned_result().await {
        Ok(context) => crate::runtime_info::GpuRuntimeDiagnostics {
            webgpu_api_present,
            context_initialized: true,
            context_available: true,
            adapter: Some(crate::runtime_info::GpuAdapterReport {
                name: context.adapter_info().name.clone(),
                vendor: context.adapter_info().vendor,
                device: context.adapter_info().device,
                device_type: format!("{:?}", context.adapter_info().device_type),
                backend: format!("{:?}", context.adapter_info().backend),
                driver: context.adapter_info().driver.clone(),
                driver_info: context.adapter_info().driver_info.clone(),
            }),
            failure_reason: None,
        },
        Err(reason) => crate::runtime_info::GpuRuntimeDiagnostics {
            webgpu_api_present,
            context_initialized,
            context_available: false,
            adapter: None,
            failure_reason: Some(reason),
        },
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_available() -> bool {
    context::get().is_some()
}

#[cfg(target_arch = "wasm32")]
#[allow(dead_code)]
pub fn is_available() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
pub async fn is_available_async() -> bool {
    if !webgpu_api_present() {
        return false;
    }
    context::get_owned().await.is_some()
}

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(target_arch = "wasm32")]
pub fn resolved_backend(_requested: ComputeBackend) -> ComputeBackend {
    ComputeBackend::Cpu
}

#[cfg(target_arch = "wasm32")]
pub async fn resolved_backend_async(requested: ComputeBackend) -> ComputeBackend {
    match requested {
        ComputeBackend::Auto => {
            if is_available_async().await {
                ComputeBackend::Gpu
            } else {
                ComputeBackend::Cpu
            }
        }
        other => other,
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn gaussian_blur_wrap_gpu(input: &FloatImage, sigma: f32) -> Option<FloatImage> {
    let ctx = context::get()?;
    blur::gaussian_blur(ctx, input, sigma).ok()
}

#[cfg(target_arch = "wasm32")]
pub fn gaussian_blur_wrap_gpu(_input: &FloatImage, _sigma: f32) -> Option<FloatImage> {
    None
}

#[cfg(target_arch = "wasm32")]
pub async fn gaussian_blur_wrap_gpu_async(input: &FloatImage, sigma: f32) -> Option<FloatImage> {
    if !webgpu_api_present() {
        return None;
    }
    let ctx = context::get_owned().await?;
    blur::gaussian_blur_async(&ctx, input, sigma).await.ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn multires_blur_wrap_gpu(
    input: &FloatImage,
    sigma_px: f32,
    scale: usize,
) -> Option<FloatImage> {
    let ctx = context::get()?;
    scale_space::multires_blur(ctx, input, sigma_px, scale).ok()
}

#[cfg(target_arch = "wasm32")]
pub fn multires_blur_wrap_gpu(
    _input: &FloatImage,
    _sigma_px: f32,
    _scale: usize,
) -> Option<FloatImage> {
    None
}

#[cfg(target_arch = "wasm32")]
pub async fn multires_blur_wrap_gpu_async(
    input: &FloatImage,
    sigma_px: f32,
    scale: usize,
) -> Option<FloatImage> {
    if !webgpu_api_present() {
        return None;
    }
    let ctx = context::get_owned().await?;
    scale_space::multires_blur_async(&ctx, input, sigma_px, scale)
        .await
        .ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn scharr_gradients_wrap_gpu(input: &FloatImage) -> Option<(FloatImage, FloatImage)> {
    let ctx = context::get()?;
    scharr::scharr_gradients(ctx, input).ok()
}

#[cfg(target_arch = "wasm32")]
pub fn scharr_gradients_wrap_gpu(_input: &FloatImage) -> Option<(FloatImage, FloatImage)> {
    None
}

#[cfg(target_arch = "wasm32")]
pub async fn scharr_gradients_wrap_gpu_async(
    input: &FloatImage,
) -> Option<(FloatImage, FloatImage)> {
    if !webgpu_api_present() {
        return None;
    }
    let ctx = context::get_owned().await?;
    scharr::scharr_gradients_async(&ctx, input).await.ok()
}

#[cfg(target_arch = "wasm32")]
fn webgpu_api_present() -> bool {
    let global = js_sys::global();
    let Ok(navigator) = js_sys::Reflect::get(&global, &"navigator".into()) else {
        return false;
    };
    if navigator.is_undefined() || navigator.is_null() {
        return false;
    }
    let Ok(gpu) = js_sys::Reflect::get(&navigator, &"gpu".into()) else {
        return false;
    };
    !gpu.is_undefined() && !gpu.is_null()
}
