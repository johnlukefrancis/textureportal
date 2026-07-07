// Path: crates/textureportal_core/tests/pipeline_outputs.rs
// Description: Pipeline output integration tests.

use std::fs;
use std::path::PathBuf;

use textureportal_core::core::image::FloatImage;
use textureportal_core::pipeline::artifacts::{
    validate_saved_artifacts, SavedArtifactExpectations,
};
use textureportal_core::pipeline::pipeline::derive_maps_from_base;
use textureportal_core::{
    derive_pbr_maps, derive_pbr_maps_memory, ComputeBackend, ExplicitMetallicMask,
    MaterialMetadataSidecar, MaterialSemantics, QualityVerdict, SurfaceIntent,
    MATERIAL_FIDELITY_BENCHMARK_VERSION,
};

fn unique_temp_dir(label: &str) -> PathBuf {
    let mut dir = std::env::temp_dir();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    dir.push(format!("textureportal_{label}_{nonce}"));
    dir
}

#[test]
fn derive_pbr_maps_writes_outputs() {
    let temp_dir = unique_temp_dir("derive");
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let input_path = temp_dir.join("input.png");
    let img = image::RgbImage::from_fn(8, 6, |x, y| {
        let v = ((x + y) % 7) as u8 * 30;
        image::Rgb([v, 255 - v, v / 2])
    });
    img.save(&input_path).expect("save input");

    let output_dir = temp_dir.join("out");
    let intent = SurfaceIntent {
        compute_backend: ComputeBackend::Cpu,
        ..Default::default()
    };
    let result = derive_pbr_maps(&input_path, &output_dir, intent).expect("derive maps");

    let paths = result.paths;
    let outputs = [
        &paths.base_color,
        &paths.normal,
        &paths.ao,
        &paths.roughness,
        &paths.metallic,
        &paths.orm,
        &paths.height,
        &paths.metadata,
    ];
    let expected_names = [
        "BaseColor.png",
        "Normal.png",
        "AO.png",
        "Roughness.png",
        "Metallic.png",
        "ORM.png",
        "Height.png",
        "TexturePortalMaterial.json",
    ];
    for (path, expected) in outputs.into_iter().zip(expected_names) {
        assert!(path.exists(), "missing output: {}", path.display());
        let name = path.file_name().unwrap().to_string_lossy();
        assert_eq!(name, expected, "unexpected name");
    }

    let base = image::open(&paths.base_color).expect("open base");
    assert_eq!(base.width(), 8);
    assert_eq!(base.height(), 6);
    let height = image::open(&paths.height).expect("open height");
    assert_eq!(height.color(), image::ColorType::L16);
    let metadata = fs::read_to_string(&paths.metadata).expect("read metadata");
    assert!(metadata.contains("textureportal_material_metadata_v1"));
    let sidecar: MaterialMetadataSidecar =
        serde_json::from_str(&metadata).expect("metadata sidecar");
    assert_eq!(sidecar.quality.maps[0].name, "BaseColor.png");
    assert_eq!(
        sidecar.artifact_integrity.validation,
        "decoded_saved_artifacts"
    );
    assert_ne!(sidecar.artifact_integrity.verdict, QualityVerdict::Fail);
    assert_eq!(
        sidecar.material_fidelity.benchmark_version,
        MATERIAL_FIDELITY_BENCHMARK_VERSION
    );
    assert_eq!(sidecar.material_fidelity.status, "not_benchmarked");
    assert_eq!(sidecar.material_fidelity.verdict, QualityVerdict::Fail);
    assert!(!sidecar.source_suitability.metrics.is_empty());
    assert_eq!(sidecar.detail_fidelity.status, "evaluated");
    assert!(sidecar
        .detail_fidelity
        .bands
        .iter()
        .any(|record| record.band == "macro"));
    assert!(sidecar
        .material_fidelity
        .issues
        .iter()
        .any(|issue| issue.code == "material_fidelity_not_benchmarked"));
    assert!(sidecar.confidence.reasons.iter().any(|reason| {
        reason == "material_profile_unclassified_generic"
            || reason == "height_polarity_requires_confirmation_or_reference"
    }));
    let height_stats = sidecar
        .quality
        .maps
        .iter()
        .find(|map| map.name == "Height.png")
        .expect("height stats");
    let decoded_height = image::open(&paths.height).expect("open height").to_luma16();
    let decoded_values: Vec<f32> = decoded_height
        .pixels()
        .map(|pixel| pixel[0] as f32 / u16::MAX as f32)
        .collect();
    let decoded_min = decoded_values.iter().copied().fold(f32::INFINITY, f32::min);
    let decoded_max = decoded_values
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    assert!((height_stats.channels[0].min - decoded_min).abs() <= 1.0 / 65535.0);
    assert!((height_stats.channels[0].max - decoded_max).abs() <= 1.0 / 65535.0);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn memory_pbr_maps_metadata_uses_decoded_artifact_stats() {
    let temp_dir = unique_temp_dir("memory");
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let input_path = temp_dir.join("input.png");
    let img = image::RgbImage::from_fn(8, 6, |x, y| {
        let v = ((x * 11 + y * 17) % 251) as u8;
        image::Rgb([v, 220_u8.saturating_sub(v / 2), v / 3])
    });
    img.save(&input_path).expect("save input");
    let input_bytes = fs::read(&input_path).expect("read input");
    let intent = SurfaceIntent {
        compute_backend: ComputeBackend::Cpu,
        ..Default::default()
    };

    let output =
        derive_pbr_maps_memory("input.png", &input_bytes, intent).expect("derive memory maps");
    let metadata_artifact = output
        .artifacts
        .iter()
        .find(|artifact| artifact.name == "TexturePortalMaterial.json")
        .expect("metadata artifact");
    let sidecar: MaterialMetadataSidecar =
        serde_json::from_slice(&metadata_artifact.bytes).expect("metadata sidecar");
    assert_eq!(
        sidecar.artifact_integrity.validation,
        "decoded_in_memory_artifacts"
    );
    assert_ne!(sidecar.artifact_integrity.verdict, QualityVerdict::Fail);
    assert_eq!(sidecar.maps, sidecar.artifact_integrity.maps);
    assert_eq!(sidecar.normal, sidecar.artifact_integrity.normal);
    assert_eq!(output.stats.quality, sidecar.quality);

    let height_artifact = output
        .artifacts
        .iter()
        .find(|artifact| artifact.name == "Height.png")
        .expect("height artifact");
    let decoded_height = image::load_from_memory(&height_artifact.bytes)
        .expect("decode height")
        .to_luma16();
    let decoded_values: Vec<f32> = decoded_height
        .pixels()
        .map(|pixel| pixel[0] as f32 / u16::MAX as f32)
        .collect();
    let decoded_min = decoded_values.iter().copied().fold(f32::INFINITY, f32::min);
    let decoded_max = decoded_values
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let height_stats = sidecar
        .quality
        .maps
        .iter()
        .find(|map| map.name == "Height.png")
        .expect("height stats");
    assert!((height_stats.channels[0].min - decoded_min).abs() <= 1.0 / 65535.0);
    assert!((height_stats.channels[0].max - decoded_max).abs() <= 1.0 / 65535.0);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn non_mixed_material_ignores_stale_metallic_mask_path() {
    let temp_dir = unique_temp_dir("stale_mask");
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let input_path = temp_dir.join("input.png");
    let img = image::RgbImage::from_fn(8, 8, |x, y| {
        let v = (80 + ((x + y) % 3) * 20) as u8;
        image::Rgb([v, 96, 72])
    });
    img.save(&input_path).expect("save input");

    let output_dir = temp_dir.join("out");
    let intent = SurfaceIntent {
        material_semantics: MaterialSemantics::Dielectric,
        metallic_mask: Some(ExplicitMetallicMask {
            path: temp_dir
                .join("missing_mask.png")
                .to_string_lossy()
                .to_string(),
            white_is_metal: true,
        }),
        compute_backend: ComputeBackend::Cpu,
        ..Default::default()
    };

    let result = derive_pbr_maps(&input_path, &output_dir, intent).expect("derive maps");
    assert_eq!(
        result.stats.effective_intent.material_semantics,
        MaterialSemantics::Dielectric
    );
    assert!(result.paths.metallic.exists());

    let metallic = image::open(&result.paths.metallic)
        .expect("open metallic")
        .to_luma8();
    assert!(metallic.pixels().all(|pixel| pixel[0] == 0));

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn gray_l16_encoder_round_trips_non_symmetric_samples() {
    let temp_dir = unique_temp_dir("l16_roundtrip");
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let path = temp_dir.join("Height.png");
    let samples = [0x0001_u16, 0x1234, 0x8001, 0xfeff];
    let image = FloatImage::from_fn(2, 2, |x, y| samples[y * 2 + x] as f32 / u16::MAX as f32);
    textureportal_core::io::fs::save_gray_linear16(&path, &image).expect("save l16");

    let decoded = image::open(&path).expect("open l16").to_luma16();
    let decoded_samples: Vec<u16> = decoded.pixels().map(|pixel| pixel[0]).collect();
    assert_eq!(decoded_samples, samples);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn saved_file_corruption_fails_artifact_validation() {
    let temp_dir = unique_temp_dir("corrupt_saved");
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let input_path = temp_dir.join("input.png");
    let img = image::RgbImage::from_fn(16, 16, |x, y| {
        let v = (64 + ((x * 5 + y * 7) % 128)) as u8;
        image::Rgb([v, 180_u8.saturating_sub(v / 2), 96])
    });
    img.save(&input_path).expect("save input");
    let loaded = textureportal_core::io::fs::load_rgb_linear(&input_path).expect("load input");
    let intent = SurfaceIntent {
        compute_backend: ComputeBackend::Cpu,
        ..Default::default()
    };
    let expected = derive_maps_from_base(&loaded, &intent).expect("derive expected");
    let output_dir = temp_dir.join("out");
    let result = derive_pbr_maps(&input_path, &output_dir, intent).expect("derive maps");

    let corrupt = image::ImageBuffer::from_pixel(16, 16, image::Luma([0_u16]));
    corrupt.save(&result.paths.height).expect("corrupt height");

    let err = validate_saved_artifacts(
        &result.paths,
        SavedArtifactExpectations {
            base_color: &expected.base_color,
            height: &expected.height,
            normal: &expected.normal,
            ao: &expected.ao,
            roughness: &expected.roughness,
            metallic: &expected.metallic,
            orm: &expected.orm,
            effective_intent: &expected.effective_intent,
        },
    )
    .expect_err("corrupt saved height must fail validation");
    assert!(err.to_string().contains("Height.png saved sample"));

    let _ = fs::remove_dir_all(&temp_dir);
}
