// Path: crates/textureportal_contract/build.rs
// Description: Build script to export TS contract types.

use std::path::PathBuf;

use ts_rs::TS;

// build.rs is a separate crate, so we include the contract types directly by
// path to avoid attempting to import the crate being built.
#[path = "src/obs.rs"]
mod obs;
#[path = "src/pipeline_types.rs"]
mod pipeline;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=../textureportal_core/src");

    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../app/src/gen");

    pipeline::GenerateMapsResponse::export_all_to(&out_dir)?;
    pipeline::StatusPayload::export_all_to(&out_dir)?;
    pipeline::SavePayload::export_all_to(&out_dir)?;
    pipeline::PathDebugPayload::export_all_to(&out_dir)?;
    pipeline::TileabilityReport::export_all_to(&out_dir)?;
    textureportal_core::MaterialProfileCatalogEntry::export_all_to(&out_dir)?;
    textureportal_core::MaterialMetadataSidecar::export_all_to(&out_dir)?;

    obs::AppLogEntry::export_all_to(&out_dir)?;
    obs::AppLogRequest::export_all_to(&out_dir)?;

    write_profile_catalog_json(&out_dir)?;
    prepend_generated_header(&out_dir.join("textureportal_contract.d.ts"))?;

    Ok(())
}

fn write_profile_catalog_json(out_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(&textureportal_core::material_profile_catalog())?;
    std::fs::write(
        out_dir.join("material_profile_catalog.json"),
        format!("{json}\n"),
    )?;
    Ok(())
}

fn prepend_generated_header(path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    const HEADER: &str = "// Path: app/src/gen/textureportal_contract.d.ts\n// Description: Generated TypeScript contracts for core pipeline and observability.\n";

    let content = std::fs::read_to_string(path)?;
    if content.starts_with("// Path: ") {
        return Ok(());
    }
    std::fs::write(path, format!("{HEADER}{content}"))?;
    Ok(())
}
