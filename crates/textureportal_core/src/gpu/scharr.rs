// Path: crates/textureportal_core/src/gpu/scharr.rs
// Description: GPU Scharr execution helpers.

use crate::core::image::FloatImage;

use bytemuck::{cast_slice, Pod, Zeroable};

use super::context::GpuContext;
use super::scharr_shader::WORKGROUP_SIZE;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    width: u32,
    height: u32,
}

#[cfg(not(target_arch = "wasm32"))]
pub fn scharr_gradients(
    ctx: &GpuContext,
    input: &FloatImage,
) -> Result<(FloatImage, FloatImage), String> {
    let width = input.width() as u32;
    let height = input.height() as u32;
    if width == 0 || height == 0 {
        return Err("empty image".into());
    }

    let device = ctx.device();
    let queue = ctx.queue();
    let buffer_size = std::mem::size_of_val(input.data()) as u64;

    let input_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-input"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&input_buffer, 0, cast_slice(input.data()));

    let dx_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-dx"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let dy_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-dy"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let params = Params { width, height };
    let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-params"),
        size: std::mem::size_of::<Params>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&params_buffer, 0, cast_slice(&[params]));

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scharr-bind-group"),
        layout: &ctx.scharr().bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: dx_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: dy_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: params_buffer.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("scharr-encoder"),
    });

    let groups_x = width.div_ceil(WORKGROUP_SIZE);
    let groups_y = height.div_ceil(WORKGROUP_SIZE);

    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("scharr-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&ctx.scharr().pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(groups_x, groups_y, 1);
    }

    let readback_dx = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-dx-readback"),
        size: buffer_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let readback_dy = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-dy-readback"),
        size: buffer_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&dx_buffer, 0, &readback_dx, 0, buffer_size);
    encoder.copy_buffer_to_buffer(&dy_buffer, 0, &readback_dy, 0, buffer_size);

    queue.submit(Some(encoder.finish()));

    let slice_dx = readback_dx.slice(..);
    let slice_dy = readback_dy.slice(..);
    let (tx_dx, rx_dx) = std::sync::mpsc::channel();
    let (tx_dy, rx_dy) = std::sync::mpsc::channel();
    slice_dx.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx_dx.send(res);
    });
    slice_dy.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx_dy.send(res);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|_| "device poll failed")?;
    rx_dx
        .recv()
        .map_err(|_| "map dx failed")?
        .map_err(|_| "map dx failed")?;
    rx_dy
        .recv()
        .map_err(|_| "map dy failed")?
        .map_err(|_| "map dy failed")?;

    let dx_data = slice_dx.get_mapped_range();
    let dy_data = slice_dy.get_mapped_range();
    let dx_vec = cast_slice(&dx_data).to_vec();
    let dy_vec = cast_slice(&dy_data).to_vec();
    drop(dx_data);
    drop(dy_data);
    readback_dx.unmap();
    readback_dy.unmap();

    let dx = FloatImage::from_vec(width as usize, height as usize, dx_vec)
        .map_err(|err| err.to_string())?;
    let dy = FloatImage::from_vec(width as usize, height as usize, dy_vec)
        .map_err(|err| err.to_string())?;
    Ok((dx, dy))
}

#[cfg(target_arch = "wasm32")]
pub async fn scharr_gradients_async(
    ctx: &GpuContext,
    input: &FloatImage,
) -> Result<(FloatImage, FloatImage), String> {
    let width = input.width() as u32;
    let height = input.height() as u32;
    if width == 0 || height == 0 {
        return Err("empty image".into());
    }

    let device = ctx.device();
    let queue = ctx.queue();
    let buffer_size = std::mem::size_of_val(input.data()) as u64;

    let input_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-input"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&input_buffer, 0, cast_slice(input.data()));

    let dx_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-dx"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let dy_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-dy"),
        size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let params = Params { width, height };
    let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-params"),
        size: std::mem::size_of::<Params>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&params_buffer, 0, cast_slice(&[params]));

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scharr-bind-group"),
        layout: &ctx.scharr().bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: dx_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: dy_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: params_buffer.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("scharr-encoder"),
    });

    let groups_x = width.div_ceil(WORKGROUP_SIZE);
    let groups_y = height.div_ceil(WORKGROUP_SIZE);

    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("scharr-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&ctx.scharr().pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(groups_x, groups_y, 1);
    }

    let readback_dx = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-dx-readback"),
        size: buffer_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let readback_dy = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scharr-dy-readback"),
        size: buffer_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&dx_buffer, 0, &readback_dx, 0, buffer_size);
    encoder.copy_buffer_to_buffer(&dy_buffer, 0, &readback_dy, 0, buffer_size);

    queue.submit(Some(encoder.finish()));

    let dx_vec = map_read_f32(&readback_dx).await?;
    let dy_vec = map_read_f32(&readback_dy).await?;

    let dx = FloatImage::from_vec(width as usize, height as usize, dx_vec)
        .map_err(|err| err.to_string())?;
    let dy = FloatImage::from_vec(width as usize, height as usize, dy_vec)
        .map_err(|err| err.to_string())?;
    Ok((dx, dy))
}

#[cfg(target_arch = "wasm32")]
async fn map_read_f32(readback: &wgpu::Buffer) -> Result<Vec<f32>, String> {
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
