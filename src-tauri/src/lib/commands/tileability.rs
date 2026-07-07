// Path: src-tauri/src/lib/commands/tileability.rs
// Description: Tauri command handler for tileability analysis.

use std::path::Path;
use std::sync::{Arc, Mutex};

use textureportal_contract::pipeline::TileabilityReport;
use textureportal_core::analysis::tileability::analyze_tileability as analyze_tileability_core;

use crate::registries::PreviewAssetRegistry;

#[tauri::command]
pub async fn analyze_tileability(
    request_id: String,
    preview_registry: tauri::State<'_, Arc<Mutex<PreviewAssetRegistry>>>,
) -> Result<TileabilityReport, String> {
    if request_id.trim().is_empty() {
        return Err("request_id is required".into());
    }
    let base_color_path = {
        let registry = preview_registry
            .lock()
            .map_err(|_| "preview registry lock poisoned".to_string())?;
        let entry = registry
            .get(&request_id)
            .ok_or_else(|| "request_id not found".to_string())?;
        entry.base_color.clone()
    };

    let report = tauri::async_runtime::spawn_blocking(move || {
        let image =
            textureportal_core::io::fs::load_rgb_linear(Path::new(base_color_path.as_str()))
                .map_err(|err| err.to_string())?;
        let report = analyze_tileability_core(&image);
        Ok::<TileabilityReport, String>(report.into())
    })
    .await
    .map_err(|err| err.to_string())??;

    Ok(report)
}
