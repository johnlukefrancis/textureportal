// Path: crates/textureportal_core/src/gpu/blur.rs
// Description: GPU blur execution helpers.

use crate::core::image::FloatImage;
use crate::filters::gaussian_wrap::gaussian_kernel_1d;

use bytemuck::{cast_slice, Pod, Zeroable};

use super::blur_shader::WORKGROUP_SIZE;
use super::context::GpuContext;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BlurParams {
    width: u32,
    height: u32,
    radius: u32,
    kernel_len: u32,
}

pub fn gaussian_blur(
    ctx: &GpuContext,
    input: &FloatImage,
    sigma: f32,
) -> Result<FloatImage, String> {
    let width = input.width() as u32;
    let height = input.height() as u32;
    let kernel = gaussian_kernel_1d(sigma);
    let kernel_len = kernel.len() as u32;
    let radius = (kernel_len as i32 - 1) / 2;
    if width == 0 || height == 0 {
        return Err("empty image".into());
    }

    let device = ctx.device();
    let queue = ctx.queue();

    let input_bytes = cast_slice(input.data());
    let buffer_size = std::mem::size_of_val(input.data()) as u64;

    let input_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("blur-input"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&input_buffer, 0, input_bytes);

    let temp_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("blur-temp"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("blur-output"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let kernel_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("blur-kernel"),
        size: (kernel.len() * std::mem::size_of::<f32>()) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&kernel_buffer, 0, cast_slice(&kernel));

    let params = BlurParams {
        width,
        height,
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
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: temp_buffer.as_entire_binding(),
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
                resource: temp_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output_buffer.as_entire_binding(),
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

    let groups_x = width.div_ceil(WORKGROUP_SIZE);
    let groups_y = height.div_ceil(WORKGROUP_SIZE);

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

    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("blur-readback"),
        size: buffer_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&output_buffer, 0, &readback, 0, buffer_size);

    queue.submit(Some(encoder.finish()));

    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv()
        .map_err(|_| "map failed")?
        .map_err(|_| "map failed")?;
    let data = slice.get_mapped_range();
    let result = cast_slice(&data).to_vec();
    drop(data);
    readback.unmap();

    FloatImage::from_vec(width as usize, height as usize, result).map_err(|err| err.to_string())
}
