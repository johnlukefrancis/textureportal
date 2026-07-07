// Path: crates/textureportal_core/src/gpu/context.rs
// Description: GPU context initialization and device selection.

use std::sync::OnceLock;

use pollster::block_on;
use wgpu::{AdapterInfo, Device, Queue};

use super::blur_pipeline::BlurPipelines;
use super::scharr_pipeline::ScharrPipeline;

pub struct GpuContext {
    device: Device,
    queue: Queue,
    adapter_info: AdapterInfo,
    blur: BlurPipelines,
    scharr: ScharrPipeline,
}

impl GpuContext {
    fn new() -> Option<Self> {
        let instance = wgpu::Instance::default();
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))?;
        let adapter_info = adapter.get_info();
        let limits = adapter.limits();
        let (device, queue) = block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("textureportal-gpu-device"),
                required_features: wgpu::Features::empty(),
                required_limits: limits,
            },
            None,
        ))
        .ok()?;

        let blur = BlurPipelines::new(&device);
        let scharr = ScharrPipeline::new(&device);

        Some(Self {
            device,
            queue,
            adapter_info,
            blur,
            scharr,
        })
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    pub fn adapter_info(&self) -> &AdapterInfo {
        &self.adapter_info
    }

    pub fn blur(&self) -> &BlurPipelines {
        &self.blur
    }

    pub fn scharr(&self) -> &ScharrPipeline {
        &self.scharr
    }
}

static GPU_CONTEXT: OnceLock<Option<GpuContext>> = OnceLock::new();

pub fn get() -> Option<&'static GpuContext> {
    GPU_CONTEXT.get_or_init(GpuContext::new).as_ref()
}

pub fn get_initialized() -> Option<&'static GpuContext> {
    GPU_CONTEXT.get().and_then(|context| context.as_ref())
}
