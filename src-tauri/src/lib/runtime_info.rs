// Path: src-tauri/src/lib/runtime_info.rs
// Description: Runtime evidence fields for startup and derive run logs.

use std::io::Read;
use std::path::Path;

pub(crate) fn startup_fields() -> serde_json::Value {
    let executable_path = std::env::current_exe().ok();
    let executable_hash = executable_path
        .as_ref()
        .and_then(|path| fnv1a64_file(path).ok())
        .map(|hash| format!("{hash:016x}"));

    serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "git_revision": env!("TEXTUREPORTAL_GIT_REVISION"),
        "platform": std::env::consts::OS,
        "app_build": {
            "profile": env!("TEXTUREPORTAL_APP_PROFILE"),
            "opt_level": env!("TEXTUREPORTAL_APP_OPT_LEVEL"),
            "debug": env!("TEXTUREPORTAL_APP_DEBUG"),
            "debug_assertions": cfg!(debug_assertions),
        },
        "core_build": textureportal_core::core_build_info(),
        "executable": {
            "path": executable_path.as_ref().map(|path| path.to_string_lossy().to_string()),
            "hash_algorithm": "fnv1a64",
            "hash": executable_hash,
        },
        "processor_count": std::thread::available_parallelism().ok().map(|count| count.get()),
        "rayon_thread_count": textureportal_core::rayon_thread_count(),
    })
}

pub(crate) fn derive_runtime_fields() -> serde_json::Value {
    serde_json::json!({
        "processor_count": std::thread::available_parallelism().ok().map(|count| count.get()),
        "rayon_thread_count": textureportal_core::rayon_thread_count(),
        "gpu_adapter": textureportal_core::gpu_adapter_report(),
    })
}

fn fnv1a64_file(path: &Path) -> std::io::Result<u64> {
    let mut file = std::fs::File::open(path)?;
    let mut buffer = [0_u8; 64 * 1024];
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(hash);
        }
        for byte in &buffer[..read] {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x1000_0000_01b3);
        }
    }
}
