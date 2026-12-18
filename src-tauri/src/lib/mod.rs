mod commands;
mod model_download;
mod obs;
mod paths;
mod protocols;
mod queues;
mod registries;
mod runtime_info;
mod ui;

use std::sync::{Arc, Mutex};

use tauri::Manager;

use model_download::ModelDownloadManager;
use paths::output_root_state::OutputRootState;
use queues::SaveQueue;
use registries::PreviewAssetRegistry;
use textureportal_core::PipelineSession;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let logger = obs::AppRunLogger::new();
    obs::panic_hook::install_panic_hook(logger.clone());
    obs::global_logger::install_global_logger(logger.clone());
    logger.log_rust(
        textureportal_contract::obs::AppLogLevel::Info,
        "app.startup",
        "run_start",
        None,
        Some(runtime_info::startup_fields().to_string()),
    );

    let session = Arc::new(Mutex::new(PipelineSession::new()));
    let save_queue = SaveQueue::new(logger.clone());
    let preview_registry = Arc::new(Mutex::new(PreviewAssetRegistry::new(None)));
    let output_root_state = OutputRootState::new();
    let model_downloader = ModelDownloadManager::new();
    let model_downloader_setup = model_downloader.clone();
    let builder = tauri::Builder::default()
        .manage(session)
        .manage(save_queue)
        .manage(preview_registry)
        .manage(output_root_state)
        .manage(model_downloader)
        .manage(logger.clone())
        .setup(move |app| {
            logger.set_app_handle(app.handle().clone());
            logger.log_rust(
                textureportal_contract::obs::AppLogLevel::Info,
                "app.startup",
                "setup_start",
                None,
                Some(
                    serde_json::json!({
                        "debug_window_requested": std::env::var("TEXTUREPORTAL_DEBUG_WINDOW").ok(),
                    })
                    .to_string(),
                ),
            );
            logger.log_rust(
                textureportal_contract::obs::AppLogLevel::Info,
                "app.startup",
                "setup_app_handle_ready",
                None,
                Some(
                    serde_json::json!({
                        "main_window": app.get_webview_window("main").is_some(),
                    })
                    .to_string(),
                ),
            );
            if let Err(err) = ui::position_main_window(app.handle()) {
                logger.log_rust(
                    textureportal_contract::obs::AppLogLevel::Warn,
                    "app.startup",
                    "main_window_position_failed",
                    None,
                    Some(serde_json::json!({ "error": err.to_string() }).to_string()),
                );
            }
            logger.log_rust(
                textureportal_contract::obs::AppLogLevel::Info,
                "app.startup",
                "main_window_position_complete",
                None,
                None,
            );
            if let Err(err) = ui::ensure_toast_window(app.handle()) {
                logger.log_rust(
                    textureportal_contract::obs::AppLogLevel::Warn,
                    "app.startup",
                    "toast_window_create_failed",
                    None,
                    Some(serde_json::json!({ "error": err.to_string() }).to_string()),
                );
            }
            logger.log_rust(
                textureportal_contract::obs::AppLogLevel::Info,
                "app.startup",
                "toast_window_setup_complete",
                None,
                Some(
                    serde_json::json!({
                        "toast_window": app.get_webview_window("toast").is_some(),
                    })
                    .to_string(),
                ),
            );
            if let Err(err) = ui::maybe_open_debug_window(app.handle()) {
                logger.log_rust(
                    textureportal_contract::obs::AppLogLevel::Warn,
                    "app.startup",
                    "debug_window_create_failed",
                    None,
                    Some(serde_json::json!({ "error": err.to_string() }).to_string()),
                );
            }
            logger.log_rust(
                textureportal_contract::obs::AppLogLevel::Info,
                "app.startup",
                "setup_complete",
                None,
                Some(
                    serde_json::json!({
                        "debug_window": app.get_webview_window("debug").is_some(),
                        "log_path": logger.current_log_path(),
                    })
                    .to_string(),
                ),
            );
            model_downloader_setup.maybe_auto_start(app.handle().clone(), logger.clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::generate_maps::generate_maps,
            commands::generate_maps::pick_input_file,
            commands::generate_maps::get_neural_status,
            commands::model_download::get_model_download_state,
            commands::model_download::start_model_download,
            commands::tileability::analyze_tileability,
            commands::obs::obs_log_frontend,
            commands::obs::obs_log_snapshot,
            commands::obs::obs_log_path,
            commands::obs::obs_open_logs_dir,
            commands::output_root::get_output_root,
            commands::output_root::set_output_root,
            commands::output_root::open_output_root,
            commands::output_root::pick_output_root
        ]);
    let builder = protocols::register_preview_protocol(builder);
    let context = tauri::generate_context!();
    builder
        .build(context)
        .expect("error while building tauri application")
        .run(|_, _| {});
}
