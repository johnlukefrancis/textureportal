// Path: crates/textureportal_core/src/gpu/image_buffer.rs
// Description: Shared GPU float-image buffer helpers.

use crate::core::image::FloatImage;

use bytemuck::cast_slice;

use super::context::GpuContext;

pub(crate) struct GpuFloatImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) buffer: wgpu::Buffer,
}

impl GpuFloatImage {
    pub(crate) fn byte_len(&self) -> u64 {
        self.width as u64 * self.height as u64 * std::mem::size_of::<f32>() as u64
    }
}

pub(crate) fn create_storage_image(
    ctx: &GpuContext,
    width: u32,
    height: u32,
    label: &'static str,
) -> Result<GpuFloatImage, String> {
    if width == 0 || height == 0 {
        return Err("empty image".to_string());
    }
    let buffer = ctx.device().create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: width as u64 * height as u64 * std::mem::size_of::<f32>() as u64,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    Ok(GpuFloatImage {
        width,
        height,
        buffer,
    })
}

pub(crate) fn upload_float_image(
    ctx: &GpuContext,
    input: &FloatImage,
    label: &'static str,
) -> Result<GpuFloatImage, String> {
    let image = create_storage_image(ctx, input.width() as u32, input.height() as u32, label)?;
    ctx.queue()
        .write_buffer(&image.buffer, 0, cast_slice(input.data()));
    Ok(image)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_float_image(
    ctx: &GpuContext,
    image: &GpuFloatImage,
    label: &'static str,
) -> Result<FloatImage, String> {
    let device = ctx.device();
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: image.byte_len(),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("textureportal-readback-encoder"),
    });
    encoder.copy_buffer_to_buffer(&image.buffer, 0, &readback, 0, image.byte_len());
    ctx.queue().submit(Some(encoder.finish()));

    let result = map_read_f32(device, &readback)?;
    FloatImage::from_vec(image.width as usize, image.height as usize, result)
        .map_err(|err| err.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn map_read_f32(
    device: &wgpu::Device,
    readback: &wgpu::Buffer,
) -> Result<Vec<f32>, String> {
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|_| "device poll failed")?;
    rx.recv()
        .map_err(|_| "map failed")?
        .map_err(|_| "map failed")?;
    let data = slice.get_mapped_range();
    let result = cast_slice(&data).to_vec();
    drop(data);
    readback.unmap();
    Ok(result)
}

#[cfg(target_arch = "wasm32")]
pub(crate) async fn read_float_image_async(
    ctx: &GpuContext,
    image: &GpuFloatImage,
    label: &'static str,
) -> Result<FloatImage, String> {
    let device = ctx.device();
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: image.byte_len(),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("textureportal-readback-encoder"),
    });
    encoder.copy_buffer_to_buffer(&image.buffer, 0, &readback, 0, image.byte_len());
    ctx.queue().submit(Some(encoder.finish()));

    let result = map_read_f32_async(&readback).await?;
    FloatImage::from_vec(image.width as usize, image.height as usize, result)
        .map_err(|err| err.to_string())
}

#[cfg(target_arch = "wasm32")]
pub(crate) async fn map_read_f32_async(readback: &wgpu::Buffer) -> Result<Vec<f32>, String> {
    let slice = readback.slice(..);
    let (tx, rx) = futures_channel::oneshot::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    rx.await
        .map_err(|_| "map failed".to_string())?
        .map_err(|_| "map failed".to_string())?;
    let data = slice.get_mapped_range();
    let result = cast_slice(&data).to_vec();
    drop(data);
    readback.unmap();
    Ok(result)
}
