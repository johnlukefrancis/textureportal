// Path: crates/textureportal_core/src/gpu/blur.rs
// Description: GPU blur execution helpers.

use crate::core::image::FloatImage;
use crate::filters::gaussian_wrap::gaussian_kernel_1d;

use bytemuck::{cast_slice, Pod, Zeroable};

use super::blur_shader::WORKGROUP_SIZE;
use super::context::GpuContext;
use super::image_buffer::{create_storage_image, upload_float_image, GpuFloatImage};

#[cfg(not(target_arch = "wasm32"))]
use super::image_buffer::read_float_image;
#[cfg(target_arch = "wasm32")]
use super::image_buffer::read_float_image_async;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BlurParams {
    width: u32,
    height: u32,
    radius: u32,
    kernel_len: u32,
}

pub(crate) fn gaussian_blur_image(
    ctx: &GpuContext,
    input: &GpuFloatImage,
    sigma: f32,
) -> Result<GpuFloatImage, String> {
    let kernel = gaussian_kernel_1d(sigma);
    let kernel_len = kernel.len() as u32;
    let radius = (kernel_len as i32 - 1) / 2;
    let device = ctx.device();
    let queue = ctx.queue();

    let temp = create_storage_image(ctx, input.width, input.height, "blur-temp")?;
    let output = create_storage_image(ctx, input.width, input.height, "blur-output")?;

    let kernel_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("blur-kernel"),
        size: (kernel.len() * std::mem::size_of::<f32>()) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&kernel_buffer, 0, cast_slice(&kernel));

    let params = BlurParams {
        width: input.width,
        height: input.height,
        radius: radius as u32,
        kernel_len,
    };
    let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("blur-params"),
        size: std::mem::size_of::<BlurParams>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&params_buffer, 0, cast_slice(&[params]));

    let bind_group_x = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("blur-bind-group-x"),
        layout: &ctx.blur().bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input.buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: temp.buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: kernel_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: params_buffer.as_entire_binding(),
            },
        ],
    });

    let bind_group_y = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("blur-bind-group-y"),
        layout: &ctx.blur().bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: temp.buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output.buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: kernel_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: params_buffer.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("blur-encoder"),
    });

    let groups_x = input.width.div_ceil(WORKGROUP_SIZE);
    let groups_y = input.height.div_ceil(WORKGROUP_SIZE);

    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("blur-x-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&ctx.blur().pipeline_x);
        pass.set_bind_group(0, &bind_group_x, &[]);
        pass.dispatch_workgroups(groups_x, groups_y, 1);
    }

    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("blur-y-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&ctx.blur().pipeline_y);
        pass.set_bind_group(0, &bind_group_y, &[]);
        pass.dispatch_workgroups(groups_x, groups_y, 1);
    }

    queue.submit(Some(encoder.finish()));
    Ok(output)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn gaussian_blur(
    ctx: &GpuContext,
    input: &FloatImage,
    sigma: f32,
) -> Result<FloatImage, String> {
    let input = upload_float_image(ctx, input, "blur-input")?;
    let output = gaussian_blur_image(ctx, &input, sigma)?;
    read_float_image(ctx, &output, "blur-readback")
}

#[cfg(target_arch = "wasm32")]
pub async fn gaussian_blur_async(
    ctx: &GpuContext,
    input: &FloatImage,
    sigma: f32,
) -> Result<FloatImage, String> {
    let input = upload_float_image(ctx, input, "blur-input")?;
    let output = gaussian_blur_image(ctx, &input, sigma)?;
    read_float_image_async(ctx, &output, "blur-readback").await
}
