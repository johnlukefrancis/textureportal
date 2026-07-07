// Path: crates/textureportal_core/src/gpu/blur_pipeline.rs
// Description: GPU blur pipeline setup.

use super::blur_shader::BLUR_SHADER;

pub struct BlurPipelines {
    pub(crate) bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) pipeline_x: wgpu::ComputePipeline,
    pub(crate) pipeline_y: wgpu::ComputePipeline,
}

impl BlurPipelines {
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("textureportal-blur-shader"),
            source: wgpu::ShaderSource::Wgsl(BLUR_SHADER.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("textureportal-blur-bindings"),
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
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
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
            label: Some("textureportal-blur-pipeline-layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline_x = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("textureportal-blur-x"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: "blur_x",
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        });

        let pipeline_y = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("textureportal-blur-y"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: "blur_y",
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        });

        Self {
            bind_group_layout,
            pipeline_x,
            pipeline_y,
        }
    }
}
