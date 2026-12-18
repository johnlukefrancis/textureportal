use textureportal_contract::pipeline::ModelDownloadState;

use crate::model_download::ModelDownloadManager;
use crate::obs::AppRunLogger;

#[tauri::command]
pub fn get_model_download_state(
    downloader: tauri::State<'_, ModelDownloadManager>,
) -> ModelDownloadState {
    downloader.snapshot()
}

#[tauri::command]
pub fn start_model_download(
    app: tauri::AppHandle,
    downloader: tauri::State<'_, ModelDownloadManager>,
    logger: tauri::State<'_, AppRunLogger>,
) -> ModelDownloadState {
    downloader.start_download(app, logger.inner().clone())
}
