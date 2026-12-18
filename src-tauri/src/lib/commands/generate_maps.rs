use std::sync::{Arc, Mutex};

use tauri::Emitter;
use textureportal_contract::obs::AppLogLevel;
use textureportal_contract::pipeline::{GenerateMapsResponse, StatusPayload, StatusState};
use textureportal_core::NeuralRuntimeStatus;

use super::generate_maps_log::{
    log_derive_done, log_derive_error, log_detail_fidelity_summary, log_generate_done,
    log_generate_start, log_material_profile_done, log_paths_resolved, log_quality_summary,
    log_source_suitability_summary, log_timing_summary,
};
use crate::obs::AppRunLogger;
use crate::paths::output_root_state::OutputRootState;
use crate::queues::SaveQueue;
use crate::registries::PreviewAssetRegistry;
use crate::ui;
use textureportal_runtime::ids;
use textureportal_runtime::paths::contract as path_contract;
use textureportal_runtime::paths::mapping::PathMapping;

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn generate_maps(
    app: tauri::AppHandle,
    input_path: String,
    output_dir: Option<String>,
    intent: Option<textureportal_core::SurfaceIntent>,
    session: tauri::State<'_, Arc<Mutex<textureportal_core::PipelineSession>>>,
    save_queue: tauri::State<'_, SaveQueue>,
    preview_registry: tauri::State<'_, Arc<Mutex<PreviewAssetRegistry>>>,
    output_root_state: tauri::State<'_, OutputRootState>,
    logger: tauri::State<'_, AppRunLogger>,
) -> Result<GenerateMapsResponse, String> {
    if input_path.trim().is_empty() {
        return Err("input_path is required".into());
    }

    let request_id = ids::next_request_id();
    log_generate_start(
        &logger,
        &request_id,
        &input_path,
        &output_dir,
        intent.as_ref(),
    );

    let mapping = PathMapping::with_output_root(output_root_state.effective());
    let output_dir =
        path_contract::resolve_output_dir_for_io_and_display(&mapping, &input_path, output_dir);
    let intent = intent.unwrap_or_default().sanitized();
    let intent_for_response = intent.clone();
    let input_path_io = path_contract::resolve_input_path_for_io(&mapping, &input_path);
    let output_dir_io_clone = output_dir.io.clone();
    let output_dir_io = mapping.map_output_path_for_io(&output_dir.io);
    let path_debug =
        path_contract::build_path_debug_payload(&input_path, &input_path_io, &output_dir);

    log_paths_resolved(
        &logger,
        &request_id,
        &input_path_io,
        output_dir_io.as_str(),
        &output_dir.display,
    );
    let _ = app.emit("textureportal-path-debug", &path_debug);
    emit_status(
        &app,
        StatusState::Processing,
        &request_id,
        &input_path,
        None,
        None,
    );
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.derive.start",
        "derive_start",
        Some(&request_id),
        None,
    );
    logger.log_rust(
        AppLogLevel::Info,
        "pipeline.material_profile.resolve.start",
        "material_profile_resolve_start",
        Some(&request_id),
        Some(
            serde_json::to_value(&intent)
                .unwrap_or_default()
                .to_string(),
        ),
    );

    let session = session.inner().clone();
    let start = std::time::Instant::now();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut session = session.lock().map_err(|_| {
            textureportal_core::TexturePortalError::InvalidInput(
                "pipeline session lock poisoned".into(),
            )
        })?;
        session.derive_pbr_maps(&input_path_io, &output_dir_io_clone, intent)
    })
    .await
    .map_err(|err| err.to_string())?;

    let result = match result {
        Ok(result) => result,
        Err(err) => {
            log_derive_error(
                &logger,
                &request_id,
                &input_path,
                &output_dir.display,
                &err.to_string(),
            );
            emit_status(
                &app,
                StatusState::Error,
                &request_id,
                &input_path,
                Some(output_dir.display.as_str()),
                Some(err.to_string()),
            );
            return Err(err.to_string());
        }
    };

    let duration_ms = start.elapsed().as_millis() as u64;
    log_derive_done(&logger, &request_id, duration_ms, &result.output.stats);
    log_material_profile_done(&logger, &request_id, &result.output.stats);
    log_timing_summary(&logger, &request_id, &result.output.stats.timings);
    log_quality_summary(&logger, &request_id, &result.output.stats);
    log_source_suitability_summary(&logger, &request_id, &result.output.stats);
    log_detail_fidelity_summary(&logger, &request_id, &result.output.stats);

    let input_path_for_status = input_path.clone();
    let output_dir_for_status = output_dir.display.clone();
    let output = result.output;
    let pending_save = result.pending_save;
    let output_paths_io = mapping.map_output_paths_for_io(output.paths.clone());
    let output_paths = mapping.map_output_paths(output.paths);
    if let Ok(mut registry) = preview_registry.lock() {
        registry.insert(request_id.clone(), output_paths_io.clone());
    }
    output_root_state.set_last_output_io(output_dir_io.as_str().to_string());

    let response = GenerateMapsResponse {
        request_id: request_id.clone(),
        input_path,
        output_dir: output_dir.display.clone(),
        output_dir_io,
        output_paths,
        output_paths_io,
        stats: output.stats,
        duration_ms,
        surface_intent: intent_for_response,
    };
    let has_pending_save = pending_save.is_some();
    let status = if has_pending_save {
        StatusState::Saving
    } else {
        StatusState::Done
    };
    emit_status(
        &app,
        status,
        &request_id,
        &input_path_for_status,
        Some(output_dir_for_status.as_str()),
        None,
    );
    let _ = app.emit("textureportal-result", &response);
    log_generate_done(
        &logger,
        &request_id,
        duration_ms,
        has_pending_save,
        &response,
    );

    if let Some(pending_save) = pending_save {
        save_queue.enqueue(
            app.clone(),
            input_path_for_status,
            output_dir_for_status,
            request_id,
            pending_save,
            None,
        );
    } else {
        ui::show_toast(&app, "Maps generated");
    }
    Ok(response)
}

fn emit_status(
    app: &tauri::AppHandle,
    state: StatusState,
    request_id: &str,
    input_path: &str,
    output_dir: Option<&str>,
    error: Option<String>,
) {
    let _ = app.emit(
        "textureportal-status",
        StatusPayload {
            state,
            request_id: request_id.to_string(),
            input_path: input_path.to_string(),
            output_dir: output_dir.map(str::to_string),
            error,
        },
    );
}

#[tauri::command]
pub async fn pick_input_file() -> Result<Option<String>, String> {
    let result = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Choose Texture")
            .add_filter("Images", &["png", "jpg", "jpeg"])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
pub fn get_neural_status() -> NeuralRuntimeStatus {
    textureportal_core::neural_runtime_status()
}
