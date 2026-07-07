// Path: crates/textureportal_core/tests/material_profile_fixtures.rs
// Description: Material profile ownership and override regression fixtures.

use textureportal_core::config::quality::{MaterialFidelityRecord, QualityVerdict};
use textureportal_core::core::image::RgbImage;
use textureportal_core::pipeline::pipeline::derive_maps_from_base;
use textureportal_core::{
    material_profile_catalog, profile_defaults, MaterialProfileId, MaterialSemantics,
    StructurePolarity, SurfaceIntent,
};

#[test]
fn default_surface_intent_is_unclassified_generic() {
    let intent = SurfaceIntent::default();
    assert_eq!(
        intent.material_profile,
        MaterialProfileId::UnclassifiedGeneric
    );
    assert_eq!(intent.structure_polarity, StructurePolarity::Auto);
    assert_eq!(intent.roughness_prior.baseline, 0.65);
    assert!(intent.relief_amplitude_m > 0.0);
    assert!(intent.roughness_prior.variation > 0.0);

    let catalog = material_profile_catalog();
    let generic = catalog
        .iter()
        .find(|entry| entry.id == MaterialProfileId::UnclassifiedGeneric)
        .expect("generic profile");
    assert_eq!(catalog[0].id, MaterialProfileId::UnclassifiedGeneric);
    assert!(generic.fidelity_requires_confirmation);
}

#[test]
fn default_surface_intent_derives_nonflat_maps_for_textured_input() {
    let base = fixture_base();
    let out = derive_maps_from_base(&base, &SurfaceIntent::default()).expect("derive generic");
    let height_range = range(out.height.data());
    let roughness_range = range(out.roughness.data());
    let ao_range = range(out.ao.data());

    assert!(height_range > 0.05, "height range was {height_range}");
    assert!(
        out.quality.normal.mean_tilt_deg > 2.0,
        "normal mean tilt was {}",
        out.quality.normal.mean_tilt_deg
    );
    assert!(ao_range > 0.02, "ao range was {ao_range}");
    assert!(
        roughness_range > 0.01,
        "roughness range was {roughness_range}"
    );
    assert_eq!(
        out.effective_intent.material_profile.id,
        MaterialProfileId::UnclassifiedGeneric
    );
}

#[test]
fn default_surface_intent_keeps_uniform_dielectric_neutral() {
    let base = RgbImage::new(48, 48, [0.44, 0.38, 0.32]);
    let out = derive_maps_from_base(&base, &SurfaceIntent::default()).expect("derive generic flat");

    assert!(out
        .height
        .data()
        .iter()
        .all(|value| (*value - 0.5).abs() <= 1e-6));
    assert!(out.quality.normal.mean_tilt_deg <= 0.02);
    assert!(out
        .ao
        .data()
        .iter()
        .all(|value| (*value - 1.0).abs() <= 1e-6));
    assert!(out.roughness.data().iter().all(|value| {
        (*value
            - out
                .effective_intent
                .material_profile
                .roughness_prior
                .baseline)
            .abs()
            <= 1e-6
    }));
    assert!(out.metallic.data().iter().all(|value| *value == 0.0));
}

#[test]
fn generic_default_material_fidelity_remains_failed() {
    let base = fixture_base();
    let out = derive_maps_from_base(&base, &SurfaceIntent::default()).expect("derive generic");
    let fidelity = MaterialFidelityRecord::not_benchmarked(&out.effective_intent);

    assert_eq!(fidelity.status, "not_benchmarked");
    assert_eq!(fidelity.verdict, QualityVerdict::Fail);
    assert!(fidelity
        .issues
        .iter()
        .any(|issue| issue.code == "material_intent_unconfirmed"));
}

#[test]
fn auto_polarity_exposes_both_candidates_without_profile_guess() {
    let base = fixture_base();
    let out = derive_maps_from_base(&base, &SurfaceIntent::default()).expect("derive generic");

    assert!(out.effective_intent.polarity_confidence < 0.65);
    assert_eq!(out.effective_intent.polarity_candidates.len(), 2);
    assert!(out
        .effective_intent
        .warnings
        .iter()
        .any(|value| value == "structure_polarity_auto_requires_candidate_confirmation"));
    assert!(out
        .effective_intent
        .warnings
        .iter()
        .any(|value| value == "material_profile_requires_intent_confirmation"));
}

#[test]
fn profile_defaults_atomically_own_profile_values() {
    let base = fixture_base();
    let intent = profile_defaults(MaterialProfileId::CleanMetal);
    let out = derive_maps_from_base(&base, &intent).expect("derive clean metal");

    assert_eq!(
        out.effective_intent.material_profile.id,
        MaterialProfileId::CleanMetal
    );
    assert_eq!(
        out.effective_intent.material_semantics,
        MaterialSemantics::Conductor
    );
    assert!(out.effective_intent.profile_default_overrides.is_empty());
    assert_eq!(out.effective_intent.material_profile.tile_span_m.x_m, 0.35);
    assert_eq!(
        out.effective_intent.material_profile.relief_amplitude_m,
        0.003
    );
    assert_eq!(out.effective_intent.material_profile.ao_distance_m, 0.008);
    assert!(out.metallic.data().iter().all(|value| *value == 1.0));
}

#[test]
fn label_only_profile_mutation_is_visible_as_explicit_overrides() {
    let base = fixture_base();
    let mut intent = SurfaceIntent::default();
    intent.material_profile = MaterialProfileId::CleanMetal;
    let out = derive_maps_from_base(&base, &intent).expect("derive label-only clean metal");
    let overrides = &out.effective_intent.profile_default_overrides;

    assert_eq!(
        out.effective_intent.material_profile.id,
        MaterialProfileId::CleanMetal
    );
    assert_eq!(
        out.effective_intent.material_semantics,
        MaterialSemantics::Dielectric
    );
    assert!(overrides.iter().any(|value| value == "tile_span_m"));
    assert!(overrides.iter().any(|value| value == "relief_amplitude_m"));
    assert!(overrides.iter().any(|value| value == "ao_distance_m"));
    assert!(overrides.iter().any(|value| value == "roughness_prior"));
    assert!(overrides.iter().any(|value| value == "material_semantics"));
    assert!(out.metallic.data().iter().all(|value| *value == 0.0));
}

fn fixture_base() -> RgbImage {
    RgbImage::from_fn(48, 48, |x, y| {
        let xf = x as f32 / 48.0;
        let yf = y as f32 / 48.0;
        let wave = (xf * std::f32::consts::TAU * 3.0).sin() * 0.16
            + (yf * std::f32::consts::TAU * 5.0).cos() * 0.08;
        let value = (0.42 + wave).clamp(0.05, 0.95);
        [value, value, value]
    })
}

fn range(values: &[f32]) -> f32 {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for value in values.iter().copied().filter(|value| value.is_finite()) {
        min = min.min(value);
        max = max.max(value);
    }
    max - min
}
