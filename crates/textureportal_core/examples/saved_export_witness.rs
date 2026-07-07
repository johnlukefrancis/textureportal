// Path: crates/textureportal_core/examples/saved_export_witness.rs
// Description: Decoded saved-export artifact-integrity witness.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use image::ColorType;
use textureportal_core::core::image::{FloatImage, RgbImage};
use textureportal_core::derive::quality::{evaluate_quality, QualityInputs};
use textureportal_core::io::fs::{
    image_color_type, load_gray_linear16, load_gray_linear8, load_rgb_linear,
    load_rgb_linear_channels,
};
use textureportal_core::MaterialMetadataSidecar;

struct ExportPaths {
    base_color: PathBuf,
    normal: PathBuf,
    ao: PathBuf,
    roughness: PathBuf,
    metallic: PathBuf,
    orm: PathBuf,
    height: PathBuf,
    metadata: PathBuf,
}

struct DecodedExport {
    base_color: RgbImage,
    normal: RgbImage,
    ao: FloatImage,
    roughness: FloatImage,
    metallic: FloatImage,
    orm: RgbImage,
    height: FloatImage,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("saved export witness failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let export_dir = required_arg(args.next(), "missing export dir")?;
    let report_arg = required_arg(args.next(), "missing report json path")?;
    let report_path = args.next().unwrap_or(report_arg);
    let export_dir = PathBuf::from(export_dir).canonicalize()?;
    let paths = export_paths(&export_dir);
    validate_color_types(&paths)?;
    let decoded = decode_export(&paths)?;
    validate_dimensions(&decoded)?;
    validate_orm(&decoded)?;
    let sidecar = load_sidecar(&paths.metadata)?;
    let quality = evaluate_quality(QualityInputs {
        base_color: &decoded.base_color,
        height: &decoded.height,
        normal: &decoded.normal,
        ao: &decoded.ao,
        roughness: &decoded.roughness,
        metallic: &decoded.metallic,
        orm: &decoded.orm,
        effective_intent: &sidecar.effective_intent,
    });
    if sidecar.maps != quality.maps
        || sidecar.normal != quality.normal
        || sidecar.quality != quality
    {
        return fail("TexturePortalMaterial.json does not match decoded saved artifacts");
    }
    if sidecar.normal_convention != "directx" {
        return fail("sidecar normal_convention must be directx");
    }

    let report = serde_json::json!({
        "status": "artifact_integrity_pass",
        "consumer": "TexturePortal decoded saved-export artifact witness",
        "export_dir": export_dir.to_string_lossy(),
        "decoded_authority": true,
        "material_fidelity_authority": false,
        "material_fidelity_status": sidecar.material_fidelity.status,
        "normal_convention": sidecar.normal_convention,
        "quality_verdict": format!("{:?}", quality.verdict),
        "maps": quality.maps,
        "normal": quality.normal,
        "pre_encode_quality_retained": sidecar.pre_encode_quality,
    });
    std::fs::write(report_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn export_paths(dir: &Path) -> ExportPaths {
    ExportPaths {
        base_color: dir.join("BaseColor.png"),
        normal: dir.join("Normal.png"),
        ao: dir.join("AO.png"),
        roughness: dir.join("Roughness.png"),
        metallic: dir.join("Metallic.png"),
        orm: dir.join("ORM.png"),
        height: dir.join("Height.png"),
        metadata: dir.join("TexturePortalMaterial.json"),
    }
}

fn validate_color_types(paths: &ExportPaths) -> Result<(), Box<dyn Error>> {
    require_color(&paths.base_color, ColorType::Rgb8, "BaseColor.png")?;
    require_color(&paths.normal, ColorType::Rgb8, "Normal.png")?;
    require_color(&paths.ao, ColorType::L8, "AO.png")?;
    require_color(&paths.roughness, ColorType::L8, "Roughness.png")?;
    require_color(&paths.metallic, ColorType::L8, "Metallic.png")?;
    require_color(&paths.orm, ColorType::Rgb8, "ORM.png")?;
    require_color(&paths.height, ColorType::L16, "Height.png")?;
    Ok(())
}

fn require_color(path: &Path, expected: ColorType, label: &str) -> Result<(), Box<dyn Error>> {
    let actual = image_color_type(path)?;
    if actual != expected {
        return fail(format!(
            "{label} color type was {actual:?}, expected {expected:?}"
        ));
    }
    Ok(())
}

fn decode_export(paths: &ExportPaths) -> Result<DecodedExport, Box<dyn Error>> {
    Ok(DecodedExport {
        base_color: load_rgb_linear(&paths.base_color)?,
        normal: load_rgb_linear_channels(&paths.normal)?,
        ao: load_gray_linear8(&paths.ao)?,
        roughness: load_gray_linear8(&paths.roughness)?,
        metallic: load_gray_linear8(&paths.metallic)?,
        orm: load_rgb_linear_channels(&paths.orm)?,
        height: load_gray_linear16(&paths.height)?,
    })
}

fn load_sidecar(path: &Path) -> Result<MaterialMetadataSidecar, Box<dyn Error>> {
    let file = std::fs::File::open(path)?;
    Ok(serde_json::from_reader(file)?)
}

fn validate_dimensions(decoded: &DecodedExport) -> Result<(), Box<dyn Error>> {
    let width = decoded.base_color.width();
    let height = decoded.base_color.height();
    for (name, w, h) in [
        (
            "Normal.png",
            decoded.normal.width(),
            decoded.normal.height(),
        ),
        ("AO.png", decoded.ao.width(), decoded.ao.height()),
        (
            "Roughness.png",
            decoded.roughness.width(),
            decoded.roughness.height(),
        ),
        (
            "Metallic.png",
            decoded.metallic.width(),
            decoded.metallic.height(),
        ),
        ("ORM.png", decoded.orm.width(), decoded.orm.height()),
        (
            "Height.png",
            decoded.height.width(),
            decoded.height.height(),
        ),
    ] {
        if w != width || h != height {
            return fail(format!(
                "{name} dimensions {w}x{h} differ from BaseColor.png"
            ));
        }
    }
    Ok(())
}

fn validate_orm(decoded: &DecodedExport) -> Result<(), Box<dyn Error>> {
    for i in 0..decoded.ao.data().len() {
        let rgb = [
            byte(decoded.orm.data()[i * 3]),
            byte(decoded.orm.data()[i * 3 + 1]),
            byte(decoded.orm.data()[i * 3 + 2]),
        ];
        let expected = [
            byte(decoded.ao.data()[i]),
            byte(decoded.roughness.data()[i]),
            byte(decoded.metallic.data()[i]),
        ];
        if rgb != expected {
            return fail(format!("ORM sample {i} was {rgb:?}, expected {expected:?}"));
        }
    }
    Ok(())
}

fn byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn required_arg(value: Option<String>, message: &'static str) -> Result<String, Box<dyn Error>> {
    value.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, message).into())
}

fn fail<T>(message: impl Into<String>) -> Result<T, Box<dyn Error>> {
    Err(std::io::Error::new(std::io::ErrorKind::Other, message.into()).into())
}
