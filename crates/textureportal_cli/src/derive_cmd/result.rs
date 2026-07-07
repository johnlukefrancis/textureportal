// Path: crates/textureportal_cli/src/derive_cmd/result.rs
// Description: Serializable result types for the derive command.

use serde::Serialize;
use textureportal_contract::pipeline::{IoPath, OutputPaths, OutputPathsIo};
use textureportal_core::{DeriveStats, SurfaceIntent};

#[derive(Serialize)]
pub(crate) struct DeriveCommandResult {
    pub(crate) schema: &'static str,
    pub(crate) status: DeriveCommandStatus,
    pub(crate) log_path: String,
    pub(crate) runs: Vec<DeriveRunResult>,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DeriveCommandStatus {
    Ok,
    PartialFailure,
    Error,
}

#[derive(Serialize)]
pub(crate) struct DeriveRunResult {
    pub(crate) request_id: String,
    pub(crate) status: DeriveRunStatus,
    pub(crate) input_path: String,
    pub(crate) output_dir: Option<String>,
    pub(crate) output_dir_io: Option<IoPath>,
    pub(crate) output_paths: Option<OutputPaths>,
    pub(crate) output_paths_io: Option<OutputPathsIo>,
    pub(crate) stats: Option<DeriveStats>,
    pub(crate) duration_ms: Option<u64>,
    pub(crate) surface_intent: SurfaceIntent,
    pub(crate) error: Option<String>,
}

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DeriveRunStatus {
    Ok,
    Error,
}

pub(crate) fn command_status(runs: &[DeriveRunResult]) -> DeriveCommandStatus {
    let failures = runs
        .iter()
        .filter(|run| run.status == DeriveRunStatus::Error)
        .count();
    match failures {
        0 => DeriveCommandStatus::Ok,
        n if n == runs.len() => DeriveCommandStatus::Error,
        _ => DeriveCommandStatus::PartialFailure,
    }
}

pub(crate) fn error_result(
    request_id: String,
    input_path: String,
    intent: SurfaceIntent,
    error: String,
) -> DeriveRunResult {
    DeriveRunResult {
        request_id,
        status: DeriveRunStatus::Error,
        input_path,
        output_dir: None,
        output_dir_io: None,
        output_paths: None,
        output_paths_io: None,
        stats: None,
        duration_ms: None,
        surface_intent: intent,
        error: Some(error),
    }
}

pub(crate) fn print_human_summary(result: &DeriveCommandResult) {
    println!("status: {:?}", result.status);
    println!("log: {}", result.log_path);
    for run in &result.runs {
        match run.status {
            DeriveRunStatus::Ok => {
                println!(
                    "ok: {} -> {}",
                    run.input_path,
                    run.output_dir.as_deref().unwrap_or("<unknown>")
                );
            }
            DeriveRunStatus::Error => {
                println!(
                    "error: {}: {}",
                    run.input_path,
                    run.error.as_deref().unwrap_or("unknown error")
                );
            }
        }
    }
}
