// Path: crates/textureportal_cli/src/derive_cmd/mod.rs
// Description: Headless PBR derivation command orchestration.

mod logging;
mod result;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use anyhow::{bail, Context, Result};
use textureportal_contract::obs::AppLogLevel;
use textureportal_contract::pipeline::IoPath;
use textureportal_core::SurfaceIntent;
use textureportal_runtime::ids;
use textureportal_runtime::paths::contract::{
    resolve_exact_output_dir_for_io_and_display, resolve_input_path_for_io,
    resolve_output_dir_for_io_and_display,
};
use textureportal_runtime::paths::mapping::PathMapping;

use crate::args::DeriveArgs;
use crate::intent::resolve_intent;
use crate::logger::CliLogger;

use logging::{log_run_start, log_run_success, progress};
use result::{
    command_status, error_result, print_human_summary, DeriveCommandResult, DeriveCommandStatus,
    DeriveRunResult, DeriveRunStatus,
};

const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg"];

pub fn run(args: DeriveArgs) -> Result<ExitCode> {
    let mut logger = CliLogger::create(args.log_dir.as_deref())?;
    let intent = resolve_intent(&args)?;
    let inputs = collect_inputs(&args.input)?;
    if args.output_dir.is_some() && inputs.len() != 1 {
        bail!("--output-dir can only be used with one input file");
    }

    logger.log_rust(
        AppLogLevel::Info,
        "cli.startup",
        "run_start",
        None,
        Some(
            serde_json::json!({
                "version": env!("CARGO_PKG_VERSION"),
                "input": args.input.to_string_lossy(),
                "input_count": inputs.len(),
                "json": args.json,
                "core_build": textureportal_core::core_build_info(),
                "rayon_thread_count": textureportal_core::rayon_thread_count(),
            })
            .to_string(),
        ),
    );

    let mapping = PathMapping::with_output_root(args.output_root_string());
    let mut runs = Vec::with_capacity(inputs.len());
    for (index, input) in inputs.iter().enumerate() {
        progress(
            args.json,
            &format!(
                "[{}/{}] deriving {}",
                index + 1,
                inputs.len(),
                input.display()
            ),
        );
        runs.push(run_one(input, &args, &intent, &mapping, &mut logger));
    }

    let status = command_status(&runs);
    let result = DeriveCommandResult {
        schema: "textureportal_cli_run_result_v1",
        status,
        log_path: logger.path().to_string_lossy().to_string(),
        runs,
    };

    if args.json {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else {
        print_human_summary(&result);
    }
    logger.log_rust(
        AppLogLevel::Info,
        "cli.done",
        "run_done",
        None,
        Some(serde_json::to_value(&result.status)?.to_string()),
    );

    if status == DeriveCommandStatus::Ok {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}

fn run_one(
    input: &Path,
    args: &DeriveArgs,
    intent: &SurfaceIntent,
    mapping: &PathMapping,
    logger: &mut CliLogger,
) -> DeriveRunResult {
    let request_id = ids::next_request_id();
    let input_path = input.to_string_lossy().to_string();
    let output = match resolve_output(args, mapping, &input_path) {
        Ok(output) => output,
        Err(err) => {
            return error_result(request_id, input_path, intent.clone(), err.to_string());
        }
    };
    let input_path_io = resolve_input_path_for_io(mapping, &input_path);

    log_run_start(
        logger,
        &request_id,
        &input_path,
        &input_path_io,
        &output.io,
        intent,
    );
    let start = Instant::now();
    let result = textureportal_core::derive_pbr_maps(&input_path_io, &output.io, intent.clone());
    match result {
        Ok(output_result) => {
            let duration_ms = start.elapsed().as_millis() as u64;
            log_run_success(logger, &request_id, duration_ms, &output_result.stats);
            DeriveRunResult {
                request_id,
                status: DeriveRunStatus::Ok,
                input_path,
                output_dir: Some(output.display),
                output_dir_io: Some(IoPath(output.io)),
                output_paths: Some(mapping.map_output_paths(output_result.paths.clone())),
                output_paths_io: Some(mapping.map_output_paths_for_io(output_result.paths)),
                stats: Some(output_result.stats),
                duration_ms: Some(duration_ms),
                surface_intent: intent.clone(),
                error: None,
            }
        }
        Err(err) => {
            logger.log_rust(
                AppLogLevel::Error,
                "pipeline.derive.error",
                "derive_failed",
                Some(&request_id),
                Some(
                    serde_json::json!({
                        "input_path": input_path,
                        "output_dir": output.display,
                        "error": err.to_string(),
                    })
                    .to_string(),
                ),
            );
            error_result(request_id, input_path, intent.clone(), err.to_string())
        }
    }
}

fn resolve_output(
    args: &DeriveArgs,
    mapping: &PathMapping,
    input_path: &str,
) -> Result<textureportal_runtime::paths::contract::OutputDirResolution> {
    if let Some(dir) = &args.output_dir {
        return Ok(resolve_exact_output_dir_for_io_and_display(
            mapping,
            dir.to_string_lossy().to_string(),
        ));
    }
    Ok(resolve_output_dir_for_io_and_display(
        mapping,
        input_path,
        args.output_root_string(),
    ))
}

fn collect_inputs(input: &Path) -> Result<Vec<PathBuf>> {
    if input.is_file() {
        return Ok(vec![input.to_path_buf()]);
    }
    if !input.is_dir() {
        bail!("input does not exist: {}", input.display());
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(input)
        .with_context(|| format!("failed to read input directory {}", input.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_file() && is_image(path))
        .collect();
    files.sort();
    if files.is_empty() {
        bail!("no supported images found under {}", input.display());
    }
    Ok(files)
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| IMAGE_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

trait OutputRootArg {
    fn output_root_string(&self) -> Option<String>;
}

impl OutputRootArg for DeriveArgs {
    fn output_root_string(&self) -> Option<String> {
        self.output_root
            .as_ref()
            .map(|path| path.to_string_lossy().to_string())
    }
}
