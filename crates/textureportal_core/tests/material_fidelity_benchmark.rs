// Path: crates/textureportal_core/tests/material_fidelity_benchmark.rs
// Description: Versioned procedural material-fidelity benchmark corpus.

use std::collections::BTreeSet;

use textureportal_core::core::image::RgbImage;
use textureportal_core::pipeline::pipeline::derive_maps_from_base;
use textureportal_core::{
    material_profile_catalog, profile_defaults, ComputeBackend, MaterialProfileId, SourceMode,
    StructurePolarity, SurfaceIntent, MATERIAL_FIDELITY_BENCHMARK_VERSION,
};

const BENCHMARK_VERSION: &str = "material_fidelity_benchmark_v1";
const FLAT_HEIGHT_EPS: f32 = 1e-6;
const FLAT_NORMAL_TILT_MAX_DEG: f32 = 0.02;
const PIGMENT_EDGE_TILT_MAX_DEG: f32 = 2.0;
const POLARITY_DELTA_MIN: f32 = 0.05;
const AO_CAVITY_SELECTIVITY_MIN: f32 = 0.08;
const ROUGHNESS_PRIOR_MEAN_EPS: f32 = 0.005;
const ROUGHNESS_SCALE_MEAN_MAX_DIFF: f32 = 0.035;
const NORMAL_SCALE_MEAN_MAX_ANGLE_DEG: f32 = 5.0;

#[derive(Clone, Copy)]
struct CorpusCase {
    id: &'static str,
    profile: MaterialProfileId,
    source_mode: SourceMode,
    polarity: StructurePolarity,
    provenance: &'static str,
}

fn corpus_cases() -> Vec<CorpusCase> {
    let mut cases = Vec::new();
    for profile in [
        MaterialProfileId::UnclassifiedGeneric,
        MaterialProfileId::DryBark,
        MaterialProfileId::DryWood,
        MaterialProfileId::MatteStone,
        MaterialProfileId::MatteGround,
        MaterialProfileId::SatinPlastic,
        MaterialProfileId::CleanMetal,
    ] {
        cases.push(CorpusCase {
            id: "profile_flat_albedo",
            profile,
            source_mode: SourceMode::Albedo,
            polarity: StructurePolarity::LightIsHigh,
            provenance: "exact uniform albedo reference",
        });
    }
    cases.extend([
        CorpusCase {
            id: "lit_low_frequency_grayscale_detail",
            profile: MaterialProfileId::DryWood,
            source_mode: SourceMode::LitCapture,
            polarity: StructurePolarity::LightIsHigh,
            provenance: "sinusoidal illumination with stripe material detail",
        },
        CorpusCase {
            id: "pigment_edge_not_relief",
            profile: MaterialProfileId::MatteStone,
            source_mode: SourceMode::Albedo,
            polarity: StructurePolarity::LightIsHigh,
            provenance: "equal-luminance chromatic step",
        },
        CorpusCase {
            id: "highlight_low_confidence",
            profile: MaterialProfileId::SatinPlastic,
            source_mode: SourceMode::LitCapture,
            polarity: StructurePolarity::LightIsHigh,
            provenance: "clipped specular square in lit capture",
        },
        CorpusCase {
            id: "noise_conservative_prior",
            profile: MaterialProfileId::DryBark,
            source_mode: SourceMode::Albedo,
            polarity: StructurePolarity::DarkIsHigh,
            provenance: "deterministic near-uniform noise",
        },
        CorpusCase {
            id: "polarity_light_high",
            profile: MaterialProfileId::MatteGround,
            source_mode: SourceMode::Albedo,
            polarity: StructurePolarity::LightIsHigh,
            provenance: "analytic sinusoidal height direction",
        },
        CorpusCase {
            id: "polarity_dark_high",
            profile: MaterialProfileId::DryBark,
            source_mode: SourceMode::Albedo,
            polarity: StructurePolarity::DarkIsHigh,
            provenance: "analytic sinusoidal height direction",
        },
    ]);
    cases
}

#[test]
fn benchmark_corpus_is_versioned_and_complete() {
    assert_eq!(BENCHMARK_VERSION, MATERIAL_FIDELITY_BENCHMARK_VERSION);
    let profile_set: BTreeSet<_> = corpus_cases()
        .iter()
        .map(|case| profile_key(case.profile))
        .collect();
    let catalog_set: BTreeSet<_> = material_profile_catalog()
        .iter()
        .map(|entry| profile_key(entry.id))
        .collect();
    assert_eq!(profile_set, catalog_set);
    for required in [
        "lit_low_frequency_grayscale_detail",
        "pigment_edge_not_relief",
        "highlight_low_confidence",
        "noise_conservative_prior",
        "polarity_light_high",
        "polarity_dark_high",
    ] {
        assert!(corpus_cases().iter().any(|case| {
            case.id == required
                && !case.provenance.is_empty()
                && case.source_mode != SourceMode::Auto
        }));
    }
}

#[test]
fn reference_map_metrics_hold_for_procedural_cases() {
    for case in corpus_cases() {
        if case.id == "profile_flat_albedo" {
            let intent = intent_for(case);
            let base = RgbImage::new(48, 48, [0.44, 0.38, 0.32]);
            let out = derive_maps_from_base(&base, &intent).expect("flat profile");
            assert!(out
                .height
                .data()
                .iter()
                .all(|value| (*value - 0.5).abs() <= FLAT_HEIGHT_EPS));
            assert!(out
                .ao
                .data()
                .iter()
                .all(|value| (*value - 1.0).abs() <= 1e-6));
            assert!(out.quality.normal.mean_tilt_deg <= FLAT_NORMAL_TILT_MAX_DEG);
            assert!(
                (mean(out.roughness.data()) - intent.roughness_prior.baseline).abs()
                    <= ROUGHNESS_PRIOR_MEAN_EPS
            );
        }
    }

    let pigment = RgbImage::from_fn(128, 96, |x, _| {
        if x < 64 {
            [0.2, 0.5, 0.2]
        } else {
            [0.5, 0.3805, 0.5]
        }
    });
    let pigment_out = derive_maps_from_base(
        &pigment,
        &intent_for_id(
            MaterialProfileId::MatteStone,
            StructurePolarity::LightIsHigh,
        ),
    )
    .expect("pigment");
    assert!(pigment_out.quality.normal.mean_tilt_deg <= PIGMENT_EDGE_TILT_MAX_DEG);

    let base = sinusoidal_albedo(128);
    let light = derive_maps_from_base(
        &base,
        &intent_for_id(
            MaterialProfileId::MatteGround,
            StructurePolarity::LightIsHigh,
        ),
    )
    .expect("light");
    let dark = derive_maps_from_base(
        &base,
        &intent_for_id(MaterialProfileId::DryBark, StructurePolarity::DarkIsHigh),
    )
    .expect("dark");
    let light_delta = light.height.get(32, 64) - light.height.get(96, 64);
    let dark_delta = dark.height.get(32, 64) - dark.height.get(96, 64);
    assert!(light_delta > POLARITY_DELTA_MIN);
    assert!(dark_delta < -POLARITY_DELTA_MIN);

    let cavity = textureportal_core::core::image::FloatImage::from_fn(32, 32, |x, y| {
        let dx = x as f32 - 16.0;
        let dy = y as f32 - 16.0;
        if (dx * dx + dy * dy).sqrt() < 4.0 {
            -0.03
        } else {
            0.0
        }
    });
    let ao = textureportal_core::derive::ao::ao_from_physical_height(&cavity, 0.01, 0.01, 0.08);
    assert!(ao.get(16, 16) + AO_CAVITY_SELECTIVITY_MIN < ao.get(4, 4));
}

#[test]
fn resolution_equivalence_holds_for_scale_change() {
    let make = |size: usize| {
        let base = sinusoidal_albedo(size);
        derive_maps_from_base(
            &base,
            &intent_for_id(MaterialProfileId::DryWood, StructurePolarity::LightIsHigh),
        )
        .expect("scale output")
    };
    let small = make(64);
    let large = make(128);
    let mut roughness_diff = 0.0;
    let mut normal_angle = 0.0;
    let mut count = 0.0;
    for y in (4..60).step_by(4) {
        for x in (4..60).step_by(4) {
            roughness_diff += (small.roughness.get(x, y) - large.roughness.get(x * 2, y * 2)).abs();
            normal_angle += angle_deg(
                decode_normal(small.normal.get(x, y)),
                decode_normal(large.normal.get(x * 2, y * 2)),
            );
            count += 1.0;
        }
    }
    assert!(roughness_diff / count <= ROUGHNESS_SCALE_MEAN_MAX_DIFF);
    assert!(normal_angle / count <= NORMAL_SCALE_MEAN_MAX_ANGLE_DEG);
}

fn intent_for(case: CorpusCase) -> SurfaceIntent {
    let mut intent = profile_defaults(case.profile);
    intent.source_mode = case.source_mode;
    intent.structure_polarity = case.polarity;
    intent.compute_backend = ComputeBackend::Cpu;
    intent
}

fn intent_for_id(profile: MaterialProfileId, polarity: StructurePolarity) -> SurfaceIntent {
    intent_for(CorpusCase {
        id: "ad_hoc",
        profile,
        source_mode: SourceMode::Albedo,
        polarity,
        provenance: "test helper",
    })
}

fn profile_key(profile: MaterialProfileId) -> &'static str {
    match profile {
        MaterialProfileId::UnclassifiedGeneric => "unclassified_generic",
        MaterialProfileId::DryBark => "dry_bark",
        MaterialProfileId::DryWood => "dry_wood",
        MaterialProfileId::MatteStone => "matte_stone",
        MaterialProfileId::MatteGround => "matte_ground",
        MaterialProfileId::SatinPlastic => "satin_plastic",
        MaterialProfileId::CleanMetal => "clean_metal",
    }
}

fn sinusoidal_albedo(size: usize) -> RgbImage {
    RgbImage::from_fn(size, size, |x, _| {
        let v = 0.5 + 0.25 * (std::f32::consts::TAU * x as f32 / size as f32).sin();
        [v, v, v]
    })
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len().max(1) as f32
}

fn decode_normal(rgb: [f32; 3]) -> [f32; 3] {
    [rgb[0] * 2.0 - 1.0, rgb[1] * 2.0 - 1.0, rgb[2] * 2.0 - 1.0]
}

fn angle_deg(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    dot.acos().to_degrees()
}
