// Path: crates/textureportal_core/src/gpu/context.rs
// Description: GPU context initialization and device selection.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::OnceLock;

#[cfg(not(target_arch = "wasm32"))]
use pollster::block_on;
#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;
use wgpu::{AdapterInfo, Device, Queue};

use super::blur_pipeline::BlurPipelines;
use super::resample_pipeline::ResamplePipelines;
use super::scharr_pipeline::ScharrPipeline;

pub struct GpuContext {
    device: Device,
    queue: Queue,
    adapter_info: AdapterInfo,
    blur: BlurPipelines,
    resample: ResamplePipelines,
    scharr: ScharrPipeline,
}

impl GpuContext {
    #[cfg(not(target_arch = "wasm32"))]
    fn new() -> Option<Self> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .ok()?;
        let adapter_info = adapter.get_info();
        let (device, queue) = block_on(adapter.request_device(&device_descriptor(
            "textureportal-gpu-device",
            required_limits(&adapter),
        )))
        .ok()?;

        let blur = BlurPipelines::new(&device);
        let resample = ResamplePipelines::new(&device);
        let scharr = ScharrPipeline::new(&device);

        Some(Self {
            device,
            queue,
            adapter_info,
            blur,
            resample,
            scharr,
        })
    }

    #[cfg(target_arch = "wasm32")]
    async fn new_async_result() -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = request_adapter(&instance).await?;
        let adapter_info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(&device_descriptor(
                "textureportal-webgpu-device",
                required_limits(&adapter),
            ))
            .await
            .map_err(|err| format!("request_device failed: {err}"))?;

        let blur = BlurPipelines::new(&device);
        let resample = ResamplePipelines::new(&device);
        let scharr = ScharrPipeline::new(&device);

        Ok(Self {
            device,
            queue,
            adapter_info,
            blur,
            resample,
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

    pub fn resample(&self) -> &ResamplePipelines {
        &self.resample
    }

    pub fn scharr(&self) -> &ScharrPipeline {
        &self.scharr
    }
}

#[cfg(not(target_arch = "wasm32"))]
static GPU_CONTEXT: OnceLock<Option<GpuContext>> = OnceLock::new();

#[cfg(target_arch = "wasm32")]
thread_local! {
    static GPU_CONTEXT: RefCell<Option<Rc<GpuContext>>> = const { RefCell::new(None) };
}

#[cfg(not(target_arch = "wasm32"))]
pub fn get() -> Option<&'static GpuContext> {
    GPU_CONTEXT.get_or_init(GpuContext::new).as_ref()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn get_initialized() -> Option<&'static GpuContext> {
    GPU_CONTEXT.get().and_then(|context| context.as_ref())
}

#[cfg(target_arch = "wasm32")]
pub async fn get_owned() -> Option<Rc<GpuContext>> {
    get_owned_result().await.ok()
}

#[cfg(target_arch = "wasm32")]
pub async fn get_owned_result() -> Result<Rc<GpuContext>, String> {
    if let Some(existing) = GPU_CONTEXT.with(|context| context.borrow().clone()) {
        return Ok(existing);
    }
    let context = Rc::new(GpuContext::new_async_result().await?);
    GPU_CONTEXT.with(|slot| {
        *slot.borrow_mut() = Some(context.clone());
    });
    Ok(context)
}

#[cfg(target_arch = "wasm32")]
pub fn get_initialized() -> Option<Rc<GpuContext>> {
    GPU_CONTEXT.with(|context| context.borrow().clone())
}

#[cfg(target_arch = "wasm32")]
async fn request_adapter(instance: &wgpu::Instance) -> Result<wgpu::Adapter, String> {
    if let Ok(adapter) = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
    {
        return Ok(adapter);
    }

    instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
        .map_err(|_| {
            "request_adapter returned no WebGPU adapter for high-performance or default preference"
                .to_string()
        })
}

fn required_limits(adapter: &wgpu::Adapter) -> wgpu::Limits {
    wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits())
}

fn device_descriptor(
    label: &'static str,
    required_limits: wgpu::Limits,
) -> wgpu::DeviceDescriptor<'static> {
    wgpu::DeviceDescriptor {
        label: Some(label),
        required_features: wgpu::Features::empty(),
        required_limits,
        memory_hints: wgpu::MemoryHints::default(),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        trace: wgpu::Trace::Off,
    }
}
