// Path: crates/textureportal_core/src/gpu/scale_space.rs
// Description: GPU-composed wrapped scale-space operations.

use crate::core::image::FloatImage;

use super::blur::gaussian_blur_image;
use super::context::GpuContext;
use super::image_buffer::upload_float_image;
use super::resample::{downsample_average, upsample_bilinear};

#[cfg(not(target_arch = "wasm32"))]
use super::image_buffer::read_float_image;
#[cfg(target_arch = "wasm32")]
use super::image_buffer::read_float_image_async;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn multires_blur(
    ctx: &GpuContext,
    input: &FloatImage,
    sigma_px: f32,
    scale: usize,
) -> Result<FloatImage, String> {
    let input_gpu = upload_float_image(ctx, input, "scale-space-input")?;
    let low = downsample_average(ctx, &input_gpu, scale)?;
    let blurred = gaussian_blur_image(ctx, &low, (sigma_px / scale as f32).max(0.25))?;
    let output = upsample_bilinear(ctx, &blurred, input.width(), input.height())?;
    read_float_image(ctx, &output, "scale-space-readback")
}

#[cfg(target_arch = "wasm32")]
pub(crate) async fn multires_blur_async(
    ctx: &GpuContext,
    input: &FloatImage,
    sigma_px: f32,
    scale: usize,
) -> Result<FloatImage, String> {
    let input_gpu = upload_float_image(ctx, input, "scale-space-input")?;
    let low = downsample_average(ctx, &input_gpu, scale)?;
    let blurred = gaussian_blur_image(ctx, &low, (sigma_px / scale as f32).max(0.25))?;
    let output = upsample_bilinear(ctx, &blurred, input.width(), input.height())?;
    read_float_image_async(ctx, &output, "scale-space-readback").await
}
