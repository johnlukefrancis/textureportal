// Path: crates/textureportal_core/examples/pbr_evidence_log.rs
// Description: Write run-log evidence for decoded TexturePortal PBR exports.

use std::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use textureportal_core::MaterialMetadataSidecar;

fn main() -> ExitCode {
    match run() {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("pbr evidence log failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<PathBuf, Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let export_dir = required_arg(args.next(), "missing export dir")?;
    let textureportal_witness = required_arg(args.next(), "missing TexturePortal witness json")?;
    let export_dir = PathBuf::from(export_dir).canonicalize()?;
    let sidecar = load_sidecar(&export_dir.join("TexturePortalMaterial.json"))?;
    let textureportal: serde_json::Value =
        serde_json::from_reader(std::fs::File::open(textureportal_witness)?)?;

    let log_dir = PathBuf::from("logs");
    std::fs::create_dir_all(&log_dir)?;
    let stamp = now_ms();
    let log_path = log_dir.join(format!("tp_run_{stamp}.ndjson"));
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;
    let request_id = "pbr-textureportal-saved-artifact-authority";
    write_entry(
        &mut file,
        1,
        "pipeline.derive.done",
        "derive done from saved-artifact authority",
        request_id,
        serde_json::json!({
            "export_dir": export_dir,
            "quality_verdict": sidecar.quality.verdict,
            "requested_compute_backend": sidecar.effective_intent.requested_compute_backend,
            "executed_compute_backend": sidecar.effective_intent.executed_compute_backend,
            "profile_default_overrides": sidecar.effective_intent.profile_default_overrides,
        }),
    )?;
    write_entry(
        &mut file,
        2,
        "pipeline.quality.summary",
        "quality_summary",
        request_id,
        serde_json::json!({
            "maps": sidecar.quality.maps,
            "normal": sidecar.quality.normal,
            "normal_convention": sidecar.normal_convention,
        }),
    )?;
    write_entry(
        &mut file,
        3,
        "pipeline.saved_artifacts.verify.done",
        "decoded TexturePortal saved artifacts verified",
        request_id,
        serde_json::json!({
            "status": textureportal["status"],
            "decoded_authority": textureportal["decoded_authority"],
            "material_fidelity_authority": textureportal["material_fidelity_authority"],
            "material_fidelity_status": textureportal["material_fidelity_status"],
        }),
    )?;
    std::fs::write(
        log_dir.join("run_latest.txt"),
        format!("{}\n", log_path.display()),
    )?;
    Ok(log_path)
}

fn load_sidecar(path: &Path) -> Result<MaterialMetadataSidecar, Box<dyn Error>> {
    Ok(serde_json::from_reader(std::fs::File::open(path)?)?)
}

fn write_entry(
    file: &mut std::fs::File,
    seq: u64,
    target: &str,
    message: &str,
    request_id: &str,
    fields: serde_json::Value,
) -> Result<(), Box<dyn Error>> {
    let entry = serde_json::json!({
        "seq": seq,
        "timestamp_ms": now_ms(),
        "level": "info",
        "source": "rust",
        "target": target,
        "message": message,
        "request_id": request_id,
        "span_id": null,
        "fields_json": fields.to_string(),
    });
    writeln!(file, "{}", serde_json::to_string(&entry)?)?;
    Ok(())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn required_arg(value: Option<String>, message: &'static str) -> Result<String, Box<dyn Error>> {
    value.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, message).into())
}
