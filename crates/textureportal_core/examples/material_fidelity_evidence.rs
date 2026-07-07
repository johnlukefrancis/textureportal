// Path: crates/textureportal_core/examples/material_fidelity_evidence.rs
// Description: Generate TexturePortal material-fidelity output evidence.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use image::{ImageBuffer, Rgba};
use textureportal_core::io::fs::save_rgb_srgb;
use textureportal_core::DetailFidelityRecord;
use textureportal_core::{derive_pbr_maps, MaterialProfileId, SourceMode, StructurePolarity};

#[path = "material_fidelity_evidence/cases.rs"]
mod evidence_cases;
use evidence_cases::{corpus_cases, intent_for};
#[path = "material_fidelity_evidence/pbr_compact_metrics.rs"]
mod pbr_compact_metrics;
#[path = "material_fidelity_evidence/pbr_corpus.rs"]
mod pbr_corpus;
#[path = "material_fidelity_evidence/pbr_corpus_manifest.rs"]
mod pbr_corpus_manifest;
#[path = "material_fidelity_evidence/pbr_corpus_stats.rs"]
mod pbr_corpus_stats;
#[path = "material_fidelity_evidence/pbr_luminance_metrics.rs"]
mod pbr_luminance_metrics;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("material fidelity evidence failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let first = args
        .next()
        .unwrap_or_else(|| "docs/screenshots/pbr_rebuild_20260624/after_local_evidence".into());
    if first == "--visualize-existing" {
        let root = PathBuf::from(required_arg(args.next(), "missing existing output root")?);
        write_existing_visuals(&root)?;
        return Ok(());
    }
    if first == "--pbr-corpus" {
        let root = PathBuf::from(required_arg(args.next(), "missing PBR corpus output root")?);
        pbr_corpus::run_pbr_corpus(&root)?;
        return Ok(());
    }
    let output_root = PathBuf::from(first);
    let bark_input = args.next().map(PathBuf::from);
    std::fs::create_dir_all(&output_root)?;
    let source_root = output_root.join("_sources");
    std::fs::create_dir_all(&source_root)?;

    if let Some(input) = bark_input {
        let out_dir = output_root.join("bark_current_Output");
        derive_pbr_maps(
            &input,
            &out_dir,
            intent_for(
                MaterialProfileId::DryBark,
                SourceMode::Albedo,
                StructurePolarity::DarkIsHigh,
            ),
        )?;
        write_visual_evidence(&out_dir)?;
    }

    for case in corpus_cases() {
        let source = source_root.join(format!("{}.png", case.id));
        save_rgb_srgb(&source, &case.image)?;
        let out_dir = output_root.join(format!("{}_Output", case.id));
        derive_pbr_maps(&source, &out_dir, case.intent)?;
        write_visual_evidence(&out_dir)?;
    }
    Ok(())
}

fn required_arg(
    value: Option<String>,
    message: &'static str,
) -> Result<String, Box<dyn std::error::Error>> {
    value.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, message).into())
}

fn write_existing_visuals(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        let is_output = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.ends_with("_Output"))
            .unwrap_or(false);
        if path.is_dir() && is_output {
            write_visual_evidence(&path)?;
        }
    }
    Ok(())
}

fn write_visual_evidence(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let metadata: serde_json::Value =
        serde_json::from_reader(std::fs::File::open(dir.join("TexturePortalMaterial.json"))?)?;
    let detail_fidelity: DetailFidelityRecord =
        serde_json::from_value(metadata["detail_fidelity"].clone()).unwrap_or_default();
    let band_path = dir.join("BandDecisions.png");
    write_band_decisions(&detail_fidelity, &band_path)?;
    write_contact_sheet(dir, &band_path, &dir.join("contact_sheet.png"))?;
    Ok(())
}

fn write_band_decisions(
    detail_fidelity: &DetailFidelityRecord,
    path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut image = ImageBuffer::from_pixel(360, 120, Rgba([18, 18, 18, 255]));
    for (idx, band) in detail_fidelity.bands.iter().enumerate() {
        let y0 = 12 + idx as u32 * 34;
        let status = if band.accepted {
            [70, 190, 120, 255]
        } else {
            [210, 80, 70, 255]
        };
        fill_rect(&mut image, 12, y0, 72, 24, Rgba(status));
        fill_rect(
            &mut image,
            96,
            y0,
            (band.confidence.clamp(0.0, 1.0) * 100.0) as u32,
            9,
            Rgba([220, 210, 150, 255]),
        );
        fill_rect(
            &mut image,
            96,
            y0 + 15,
            (band.supported_area.clamp(0.0, 1.0) * 100.0) as u32,
            9,
            Rgba([100, 155, 220, 255]),
        );
        fill_rect(
            &mut image,
            212,
            y0 + 15,
            (band.supported_slope_energy.clamp(0.0, 0.08) / 0.08 * 100.0) as u32,
            9,
            Rgba([170, 130, 230, 255]),
        );
    }
    image.save(path)?;
    Ok(())
}

fn write_contact_sheet(
    dir: &Path,
    band_path: &Path,
    out: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let files = [
        "BaseColor.png",
        "Height.png",
        "Normal.png",
        "AO.png",
        "Roughness.png",
        "Metallic.png",
        "ORM.png",
    ];
    let thumb = 128u32;
    let mut sheet = ImageBuffer::from_pixel(thumb * 4, thumb * 2, Rgba([10, 10, 10, 255]));
    for (idx, file) in files.iter().enumerate() {
        paste_thumb(
            &mut sheet,
            &dir.join(file),
            (idx as u32 % 4) * thumb,
            (idx as u32 / 4) * thumb,
        )?;
    }
    paste_thumb(&mut sheet, band_path, thumb * 3, thumb)?;
    sheet.save(out)?;
    Ok(())
}

fn paste_thumb(
    sheet: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    path: &Path,
    x0: u32,
    y0: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let thumb = image::open(path)?.resize_exact(128, 128, image::imageops::FilterType::Triangle);
    image::imageops::overlay(sheet, &thumb.to_rgba8(), x0.into(), y0.into());
    Ok(())
}

fn fill_rect(
    image: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    c: Rgba<u8>,
) {
    for yy in y..(y + h).min(image.height()) {
        for xx in x..(x + w).min(image.width()) {
            image.put_pixel(xx, yy, c);
        }
    }
}
