// Path: crates/textureportal_contract/src/pipeline_types.rs
// Description: Pipeline contract types (paths, outputs, status).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use textureportal_core::analysis::TileabilityReport as CoreTileabilityReport;
use textureportal_core::{
    DeriveStats, DeriveTimings, OutputPaths as CoreOutputPaths, SurfaceIntent,
};

use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts", type = "string")]
pub struct IoPath(pub String);

impl IoPath {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn as_path(&self) -> &Path {
        Path::new(self.as_str())
    }
}

impl AsRef<Path> for IoPath {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum StatusState {
    Processing,
    Saving,
    Done,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct StatusPayload {
    pub state: StatusState,
    pub request_id: String,
    pub input_path: String,
    pub output_dir: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct OutputPaths {
    pub base_color: String,
    pub normal: String,
    pub ao: String,
    pub roughness: String,
    pub metallic: String,
    pub orm: String,
    pub height: String,
    pub metadata: String,
}

impl From<CoreOutputPaths> for OutputPaths {
    fn from(paths: CoreOutputPaths) -> Self {
        Self {
            base_color: paths.base_color.to_string_lossy().to_string(),
            normal: paths.normal.to_string_lossy().to_string(),
            ao: paths.ao.to_string_lossy().to_string(),
            roughness: paths.roughness.to_string_lossy().to_string(),
            metallic: paths.metallic.to_string_lossy().to_string(),
            orm: paths.orm.to_string_lossy().to_string(),
            height: paths.height.to_string_lossy().to_string(),
            metadata: paths.metadata.to_string_lossy().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct OutputPathsIo {
    pub base_color: IoPath,
    pub normal: IoPath,
    pub ao: IoPath,
    pub roughness: IoPath,
    pub metallic: IoPath,
    pub orm: IoPath,
    pub height: IoPath,
    pub metadata: IoPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct GenerateMapsResponse {
    pub request_id: String,
    pub input_path: String,
    pub output_dir: String,
    pub output_dir_io: IoPath,
    pub output_paths: OutputPaths,
    pub output_paths_io: OutputPathsIo,
    pub stats: DeriveStats,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub surface_intent: SurfaceIntent,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct SavePayload {
    pub request_id: String,
    pub output_dir: String,
    pub timings: DeriveTimings,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct TileabilityReport {
    pub score_percent: f32,
    pub edge_match_score_percent: f32,
    pub band_hf_similarity_score_percent: f32,
    pub continuity_score_percent: f32,
    pub frame_score_percent: f32,
    pub seamless_score_percent: f32,
    #[ts(type = "number")]
    pub stripe_width: u32,
    #[ts(type = "number")]
    pub sample_count: u32,
    pub score_lr: f32,
    pub score_tb: f32,
    pub error_lr: f32,
    pub error_tb: f32,
    pub color_lr: f32,
    pub color_tb: f32,
    pub gradient_lr: f32,
    pub gradient_tb: f32,
    pub band_hf_edge_energy_lr: f32,
    pub band_hf_edge_energy_tb: f32,
    pub band_hf_inner_energy_lr: f32,
    pub band_hf_inner_energy_tb: f32,
    pub band_hf_similarity_lr: f32,
    pub band_hf_similarity_tb: f32,
    pub band_hf_similarity_error_lr: f32,
    pub band_hf_similarity_error_tb: f32,
    pub continuity_score_lr: f32,
    pub continuity_score_tb: f32,
    pub continuity_error_lr: f32,
    pub continuity_error_tb: f32,
    pub frame_error_lr: f32,
    pub frame_error_tb: f32,
}

impl From<CoreTileabilityReport> for TileabilityReport {
    fn from(report: CoreTileabilityReport) -> Self {
        Self {
            score_percent: report.score_percent,
            edge_match_score_percent: report.edge_match_score_percent,
            band_hf_similarity_score_percent: report.band_hf_similarity_score_percent,
            continuity_score_percent: report.continuity_score_percent,
            frame_score_percent: report.frame_score_percent,
            seamless_score_percent: report.seamless_score_percent,
            stripe_width: report.stripe_width,
            sample_count: report.sample_count,
            score_lr: report.score_lr,
            score_tb: report.score_tb,
            error_lr: report.error_lr,
            error_tb: report.error_tb,
            color_lr: report.color_lr,
            color_tb: report.color_tb,
            gradient_lr: report.gradient_lr,
            gradient_tb: report.gradient_tb,
            band_hf_edge_energy_lr: report.band_hf_edge_energy_lr,
            band_hf_edge_energy_tb: report.band_hf_edge_energy_tb,
            band_hf_inner_energy_lr: report.band_hf_inner_energy_lr,
            band_hf_inner_energy_tb: report.band_hf_inner_energy_tb,
            band_hf_similarity_lr: report.band_hf_similarity_lr,
            band_hf_similarity_tb: report.band_hf_similarity_tb,
            band_hf_similarity_error_lr: report.band_hf_similarity_error_lr,
            band_hf_similarity_error_tb: report.band_hf_similarity_error_tb,
            continuity_score_lr: report.continuity_score_lr,
            continuity_score_tb: report.continuity_score_tb,
            continuity_error_lr: report.continuity_error_lr,
            continuity_error_tb: report.continuity_error_tb,
            frame_error_lr: report.frame_error_lr,
            frame_error_tb: report.frame_error_tb,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct EnvSnapshot {
    pub textureportal_output_dir: Option<String>,
    pub textureportal_win_path: Option<String>,
    pub textureportal_wsl_path: Option<String>,
    pub textureportal_wsl_distro: Option<String>,
    pub textureforge_output_dir: Option<String>,
    pub textureforge_win_path: Option<String>,
    pub textureforge_wsl_path: Option<String>,
    pub textureforge_wsl_distro: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct PathDebugPayload {
    pub contract_version: String,
    pub env: EnvSnapshot,
    pub input_path_raw: String,
    pub input_path_io: IoPath,
    pub output_dir_raw: String,
    pub output_dir_io: IoPath,
    pub output_dir_display: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum ModelDownloadPhase {
    Ready,
    Missing,
    Downloading,
    Verifying,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct ModelDownloadState {
    pub phase: ModelDownloadPhase,
    pub model_name: String,
    #[ts(type = "number")]
    pub bytes_downloaded: u64,
    #[ts(type = "number")]
    pub bytes_total: u64,
    pub percent: u8,
    pub error: Option<String>,
    pub target_path: Option<String>,
}
