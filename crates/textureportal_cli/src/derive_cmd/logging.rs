// Path: crates/textureportal_cli/src/derive_cmd/logging.rs
// Description: Structured logging helpers for CLI derivation.

use textureportal_contract::obs::AppLogLevel;
use textureportal_core::{DeriveStats, SurfaceIntent};

use crate::logger::CliLogger;

pub(crate) fn log_run_start(
    logger: &mut CliLogger,
    request_id: &str,
    input_path: &str,
    input_path_io: &str,
    output_dir_io: &str,
    intent: &SurfaceIntent,
) {
    logger.log_rust(
        AppLogLevel::Info,
        "cmd.textureportal_cli.derive.start",
        "derive_start",
        Some(request_id),
        Some(
            serde_json::json!({
                "input_path": input_path,
                "input_path_io": input_path_io,
                "output_dir_io": output_dir_io,
                "surface_intent": intent,
            })
            .to_string(),
        ),
    );
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.material_profile.resolve.start",
        "material_profile_resolve_start",
        Some(request_id),
        Some(serde_json::to_value(intent).unwrap_or_default().to_string()),
    );
}

pub(crate) fn log_run_success(
    logger: &mut CliLogger,
    request_id: &str,
    duration_ms: u64,
    stats: &DeriveStats,
) {
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.material_profile.resolve.done",
        "material_profile_resolve_done",
        Some(request_id),
        Some(
            serde_json::to_value(&stats.effective_intent)
                .unwrap_or_default()
                .to_string(),
        ),
    );
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.derive.done",
        "derive_done",
        Some(request_id),
        Some(
            serde_json::json!({
                "duration_ms": duration_ms,
                "width": stats.width,
                "height": stats.height,
                "timings": &stats.timings,
                "runtime": {
                    "rayon_thread_count": textureportal_core::rayon_thread_count(),
                    "gpu_adapter": textureportal_core::gpu_adapter_report(),
                },
            })
            .to_string(),
        ),
    );
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.quality.summary",
        "quality_summary",
        Some(request_id),
        Some(
            serde_json::json!({
                "verdict": format!("{:?}", stats.quality.verdict),
                "issues": &stats.quality.issues,
                "normal": &stats.quality.normal,
                "maps": &stats.quality.maps,
                "effective_intent": &stats.effective_intent,
            })
            .to_string(),
        ),
    );
    logger.log_rust(
        AppLogLevel::Info,
        "cmd.textureportal_cli.derive.done",
        "derive_done",
        Some(request_id),
        Some(serde_json::json!({ "duration_ms": duration_ms }).to_string()),
    );
}

pub(crate) fn progress(json: bool, message: &str) {
    if json {
        eprintln!("{message}");
    } else {
        println!("{message}");
    }
}
