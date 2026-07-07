// Path: crates/textureportal_core/src/gpu/resample_pipeline.rs
// Description: GPU resampling pipeline setup.

use super::resample_shader::RESAMPLE_SHADER;

pub struct ResamplePipelines {
    pub(crate) bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) downsample_average: wgpu::ComputePipeline,
    pub(crate) upsample_bilinear: wgpu::ComputePipeline,
}

impl ResamplePipelines {
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("textureportal-resample-shader"),
            source: wgpu::ShaderSource::Wgsl(RESAMPLE_SHADER.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("textureportal-resample-bindings"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("textureportal-resample-layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let downsample_average = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("textureportal-downsample-average"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some("downsample_average"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });

        let upsample_bilinear = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("textureportal-upsample-bilinear"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some("upsample_bilinear"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });

        Self {
            bind_group_layout,
            downsample_average,
            upsample_bilinear,
        }
    }
}
