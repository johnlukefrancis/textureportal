// Path: crates/textureportal_core/src/runtime_info.rs
// Description: Core build and runtime diagnostics for observability.

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct CoreBuildInfo {
    pub profile: &'static str,
    pub opt_level: &'static str,
    pub debug: &'static str,
    pub debug_assertions: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct GpuAdapterReport {
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub device_type: String,
    pub backend: String,
    pub driver: String,
    pub driver_info: String,
}

pub fn core_build_info() -> CoreBuildInfo {
    CoreBuildInfo {
        profile: env!("TEXTUREPORTAL_CORE_PROFILE"),
        opt_level: env!("TEXTUREPORTAL_CORE_OPT_LEVEL"),
        debug: env!("TEXTUREPORTAL_CORE_DEBUG"),
        debug_assertions: cfg!(debug_assertions),
    }
}

pub fn rayon_thread_count() -> usize {
    rayon::current_num_threads()
}

pub fn gpu_adapter_report() -> Option<GpuAdapterReport> {
    crate::gpu::adapter_info().map(|info| GpuAdapterReport {
        name: info.name,
        vendor: info.vendor,
        device: info.device,
        device_type: format!("{:?}", info.device_type),
        backend: format!("{:?}", info.backend),
        driver: info.driver,
        driver_info: info.driver_info,
    })
}
