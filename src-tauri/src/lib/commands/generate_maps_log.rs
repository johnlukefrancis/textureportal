// Path: src-tauri/src/lib/commands/generate_maps_log.rs
// Description: Structured run-log helpers for map generation commands.

use textureportal_contract::obs::AppLogLevel;
use textureportal_contract::pipeline::GenerateMapsResponse;
use textureportal_core::{DeriveStats, DeriveTimings};

use crate::{obs::AppRunLogger, runtime_info};

pub(super) fn log_generate_start(
    logger: &AppRunLogger,
    request_id: &str,
    input_path: &str,
    output_dir: &Option<String>,
    intent: Option<&textureportal_core::SurfaceIntent>,
) {
    logger.log_rust(
        AppLogLevel::Info,
        "cmd.generate_maps.start",
        "generate_maps_start",
        Some(request_id),
        Some(
            serde_json::json!({
                "input_path": input_path,
                "output_dir_arg": output_dir,
                "compute_backend": format!("{:?}", intent.map(|o| &o.compute_backend)),
            })
            .to_string(),
        ),
    );
}

pub(super) fn log_paths_resolved(
    logger: &AppRunLogger,
    request_id: &str,
    input_path_io: &str,
    output_dir_io: &str,
    output_dir_display: &str,
) {
    logger.log_rust(
        AppLogLevel::Debug,
        "paths.resolve.done",
        "paths_resolved",
        Some(request_id),
        Some(
            serde_json::json!({
                "input_path_io": input_path_io,
                "output_dir_io": output_dir_io,
                "output_dir_display": output_dir_display,
            })
            .to_string(),
        ),
    );
}

pub(super) fn log_derive_error(
    logger: &AppRunLogger,
    request_id: &str,
    input_path: &str,
    output_dir: &str,
    error: &str,
) {
    logger.log_rust(
        AppLogLevel::Error,
        "pipeline.derive.error",
        "derive_failed",
        Some(request_id),
        Some(
            serde_json::json!({
                "error": error,
                "error_debug": error,
                "input_path": input_path,
                "output_dir": output_dir,
            })
            .to_string(),
        ),
    );
}

pub(super) fn log_derive_done(
    logger: &AppRunLogger,
    request_id: &str,
    duration_ms: u64,
    stats: &DeriveStats,
) {
    let derive_msg = format!(
        "derive done {}x{} in {}ms",
        stats.width, stats.height, duration_ms
    );
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.derive.done",
        &derive_msg,
        Some(request_id),
        Some(
            serde_json::json!({
                "duration_ms": duration_ms,
                "width": stats.width,
                "height": stats.height,
                "base_color_preserved": stats.base_color_preserved,
                "effective_intent": serde_json::to_value(&stats.effective_intent).unwrap_or_default(),
                "quality_verdict": format!("{:?}", stats.quality.verdict),
                "timings": serde_json::to_value(&stats.timings).unwrap_or_default(),
                "runtime": runtime_info::derive_runtime_fields(),
            })
            .to_string(),
        ),
    );
}

pub(super) fn log_material_profile_done(
    logger: &AppRunLogger,
    request_id: &str,
    stats: &DeriveStats,
) {
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.material_profile.resolve.done",
        "material_profile_resolve_done",
        Some(request_id),
        Some(
            serde_json::json!({
                "effective_intent": serde_json::to_value(&stats.effective_intent).unwrap_or_default(),
                "warnings": &stats.effective_intent.warnings,
            })
            .to_string(),
        ),
    );
}

pub(super) fn log_timing_summary(logger: &AppRunLogger, request_id: &str, t: &DeriveTimings) {
    let save_total = t.save_wall_ms;
    let mut parts = vec![format!("load={}ms", t.load_ms)];
    parts.extend([
        format!("source={}ms", t.source_ms),
        format!("structure={}ms", t.structure_ms),
        format!("height={}ms", t.height_ms),
        format!("normal={}ms", t.normal_ms),
        format!("ao={}ms", t.ao_ms),
        format!("roughness={}ms", t.roughness_ms),
        format!("metallic={}ms", t.metallic_ms),
        format!("quality={}ms", t.quality_ms),
        format!("pack={}ms", t.pack_ms),
        format!("save={}ms", save_total),
        format!("total={}ms", t.total_ms),
    ]);
    logger.log_rust(
        AppLogLevel::Debug,
        "pipeline.derive.timings",
        &format!("timings {}", parts.join(" ")),
        Some(request_id),
        Some(serde_json::to_value(t).unwrap_or_default().to_string()),
    );
}

pub(super) fn log_quality_summary(logger: &AppRunLogger, request_id: &str, stats: &DeriveStats) {
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.quality.summary",
        "quality_summary",
        Some(request_id),
        Some(
            serde_json::json!({
                "verdict": format!("{:?}", stats.quality.verdict),
                "issues": serde_json::to_value(&stats.quality.issues).unwrap_or_default(),
                "normal": serde_json::to_value(&stats.quality.normal).unwrap_or_default(),
                "maps": serde_json::to_value(&stats.quality.maps).unwrap_or_default(),
                "effective_intent": serde_json::to_value(&stats.effective_intent).unwrap_or_default(),
            })
            .to_string(),
        ),
    );
}

pub(super) fn log_source_suitability_summary(
    logger: &AppRunLogger,
    request_id: &str,
    stats: &DeriveStats,
) {
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.source_suitability.summary",
        "source_suitability_summary",
        Some(request_id),
        Some(
            serde_json::json!({
                "overall": format!("{:?}", stats.source_suitability.overall),
                "maps": serde_json::to_value(&stats.source_suitability.maps).unwrap_or_default(),
                "metrics": serde_json::to_value(&stats.source_suitability.metrics).unwrap_or_default(),
                "warnings": &stats.source_suitability.warnings,
            })
            .to_string(),
        ),
    );
}

pub(super) fn log_detail_fidelity_summary(
    logger: &AppRunLogger,
    request_id: &str,
    stats: &DeriveStats,
) {
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.detail_fidelity.summary",
        "detail_fidelity_summary",
        Some(request_id),
        Some(
            serde_json::json!({
                "status": &stats.detail_fidelity.status,
                "normal_map_confidence": stats.detail_fidelity.normal_map_confidence,
                "height_map_confidence": stats.detail_fidelity.height_map_confidence,
                "ao_map_confidence": stats.detail_fidelity.ao_map_confidence,
                "roughness_map_confidence": stats.detail_fidelity.roughness_map_confidence,
                "bands": serde_json::to_value(&stats.detail_fidelity.bands).unwrap_or_default(),
            })
            .to_string(),
        ),
    );
}

pub(super) fn log_generate_done(
    logger: &AppRunLogger,
    request_id: &str,
    duration_ms: u64,
    has_pending_save: bool,
    response: &GenerateMapsResponse,
) {
    logger.log_rust(
        AppLogLevel::Info,
        "cmd.generate_maps.done",
        &format!("generate_maps done in {duration_ms}ms"),
        Some(request_id),
        Some(
            serde_json::json!({
                "duration_ms": duration_ms,
                "has_pending_save": has_pending_save,
                "output_dir": &response.output_dir,
                "output_paths": serde_json::to_value(&response.output_paths).unwrap_or_default(),
            })
            .to_string(),
        ),
    );
}
