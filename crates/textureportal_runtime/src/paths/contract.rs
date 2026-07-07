// Path: crates/textureportal_runtime/src/paths/contract.rs
// Description: Shared path contract helpers for IO/display mapping.

use crate::paths::mapping::PathMapping;
use crate::paths::mapping_utils::{maybe_prefix_long_path, normalize_unc_for_io};
use textureportal_contract::pipeline::{EnvSnapshot, IoPath, PathDebugPayload};

const PATH_CONTRACT_VERSION: &str = "2026-01-11";

#[derive(Debug, Clone)]
pub struct OutputDirResolution {
    pub raw: String,
    pub io: String,
    pub display: String,
}

pub fn resolve_output_dir_for_io_and_display(
    mapping: &PathMapping,
    input_path: &str,
    output_root: Option<String>,
) -> OutputDirResolution {
    let raw = output_root
        .map(|root| mapping.output_subdir(&root, input_path))
        .unwrap_or_else(|| mapping.default_output_dir(input_path));
    resolve_raw_output_dir(mapping, raw)
}

pub fn resolve_exact_output_dir_for_io_and_display(
    mapping: &PathMapping,
    output_dir: String,
) -> OutputDirResolution {
    resolve_raw_output_dir(mapping, output_dir)
}

pub fn resolve_input_path_for_io(mapping: &PathMapping, input_path: &str) -> String {
    if !cfg!(target_os = "windows") {
        return input_path.to_string();
    }
    if let Some(normalized) = normalize_unc_for_io(input_path) {
        return maybe_prefix_long_path(&normalized);
    }
    if let Some(unc) = mapping.wsl_to_unc(input_path) {
        return maybe_prefix_long_path(&unc);
    }
    maybe_prefix_long_path(input_path)
}

pub fn build_path_debug_payload(
    input_path: &str,
    input_path_io: &str,
    output: &OutputDirResolution,
) -> PathDebugPayload {
    PathDebugPayload {
        contract_version: PATH_CONTRACT_VERSION.to_string(),
        env: EnvSnapshot::capture(),
        input_path_raw: input_path.to_string(),
        input_path_io: IoPath(input_path_io.to_string()),
        output_dir_raw: output.raw.clone(),
        output_dir_io: IoPath(output.io.clone()),
        output_dir_display: output.display.clone(),
    }
}

fn resolve_raw_output_dir(mapping: &PathMapping, raw: String) -> OutputDirResolution {
    let raw_for_io = normalize_unc_for_io(&raw).unwrap_or_else(|| raw.clone());
    let (io, display) = mapping.resolve_output_dir(&raw_for_io);
    let io = normalize_unc_for_io(&io).unwrap_or(io);
    let io = maybe_prefix_long_path(&io);
    OutputDirResolution { raw, io, display }
}
