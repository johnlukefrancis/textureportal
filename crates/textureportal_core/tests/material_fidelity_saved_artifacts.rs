// Path: crates/textureportal_core/tests/material_fidelity_saved_artifacts.rs
// Description: Saved-artifact checks for the material fidelity benchmark corpus.

use std::fs;
use std::path::PathBuf;

use textureportal_core::{
    derive_pbr_maps, profile_defaults, ComputeBackend, MaterialMetadataSidecar, MaterialProfileId,
    StructurePolarity,
};

#[test]
fn saved_artifacts_publish_complete_set_with_fidelity_pending() {
    let temp = unique_temp_dir("saved");
    fs::create_dir_all(&temp).expect("temp dir");
    let input = temp.join("input.png");
    image::RgbImage::from_fn(32, 32, |x, y| {
        let v = (80 + ((x * 7 + y * 11) % 96)) as u8;
        image::Rgb([v, v.saturating_add(12), v.saturating_sub(20)])
    })
    .save(&input)
    .expect("input");

    let mut intent = profile_defaults(MaterialProfileId::DryWood);
    intent.structure_polarity = StructurePolarity::LightIsHigh;
    intent.compute_backend = ComputeBackend::Cpu;
    let out = derive_pbr_maps(&input, temp.join("out"), intent).expect("derive saved");
    let sidecar: MaterialMetadataSidecar =
        serde_json::from_reader(fs::File::open(&out.paths.metadata).expect("metadata"))
            .expect("sidecar");

    assert_eq!(
        sidecar.artifact_integrity.validation,
        "decoded_saved_artifacts"
    );
    assert_eq!(sidecar.material_fidelity.status, "not_benchmarked");
    assert_eq!(sidecar.detail_fidelity.status, "evaluated");
    assert!(!sidecar.source_suitability.maps.is_empty());
    assert!(!sidecar.detail_fidelity.bands.is_empty());
    for path in [
        out.paths.base_color,
        out.paths.normal,
        out.paths.ao,
        out.paths.roughness,
        out.paths.metallic,
        out.paths.orm,
        out.paths.height,
        out.paths.metadata,
    ] {
        assert!(path.exists(), "missing saved artifact {}", path.display());
    }
    let _ = fs::remove_dir_all(&temp);
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let mut dir = std::env::temp_dir();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    dir.push(format!("textureportal_benchmark_{label}_{nonce}"));
    dir
}
