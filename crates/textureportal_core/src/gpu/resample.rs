// Path: crates/textureportal_core/src/gpu/resample.rs
// Description: GPU resampling execution helpers.

use bytemuck::{cast_slice, Pod, Zeroable};

use super::context::GpuContext;
use super::image_buffer::{create_storage_image, GpuFloatImage};
use super::resample_shader::WORKGROUP_SIZE;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ResampleParams {
    input_width: u32,
    input_height: u32,
    output_width: u32,
    output_height: u32,
    scale: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

pub(crate) fn downsample_average(
    ctx: &GpuContext,
    input: &GpuFloatImage,
    scale: usize,
) -> Result<GpuFloatImage, String> {
    let scale = scale.max(1) as u32;
    let output_width = input.width.div_ceil(scale).max(1);
    let output_height = input.height.div_ceil(scale).max(1);
    dispatch_resample(
        ctx,
        input,
        output_width,
        output_height,
        scale,
        &ctx.resample().downsample_average,
        "downsample-average",
        "downsample-average-output",
    )
}

pub(crate) fn upsample_bilinear(
    ctx: &GpuContext,
    input: &GpuFloatImage,
    width: usize,
    height: usize,
) -> Result<GpuFloatImage, String> {
    dispatch_resample(
        ctx,
        input,
        width.max(1) as u32,
        height.max(1) as u32,
        1,
        &ctx.resample().upsample_bilinear,
        "upsample-bilinear",
        "upsample-bilinear-output",
    )
}

fn dispatch_resample(
    ctx: &GpuContext,
    input: &GpuFloatImage,
    output_width: u32,
    output_height: u32,
    scale: u32,
    pipeline: &wgpu::ComputePipeline,
    label: &'static str,
    output_label: &'static str,
) -> Result<GpuFloatImage, String> {
    let device = ctx.device();
    let output = create_storage_image(ctx, output_width, output_height, output_label)?;
    let params = ResampleParams {
        input_width: input.width,
        input_height: input.height,
        output_width,
        output_height,
        scale,
        _pad0: 0,
        _pad1: 0,
        _pad2: 0,
    };
    let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("resample-params"),
        size: std::mem::size_of::<ResampleParams>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    ctx.queue()
        .write_buffer(&params_buffer, 0, cast_slice(&[params]));

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("resample-bind-group"),
        layout: &ctx.resample().bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input.buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output.buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: params_buffer.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("resample-encoder"),
    });

    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some(label),
            timestamp_writes: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(
            output_width.div_ceil(WORKGROUP_SIZE),
            output_height.div_ceil(WORKGROUP_SIZE),
            1,
        );
    }

    ctx.queue().submit(Some(encoder.finish()));
    Ok(output)
}
