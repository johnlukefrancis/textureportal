// Path: crates/textureportal_core/examples/material_fidelity_evidence/pbr_corpus_manifest.rs
// Description: Manifest contract and intent mapping for tracked PBR corpus cases.

use serde::{Deserialize, Serialize};
use textureportal_core::{
    profile_defaults, ComputeBackend, MaterialProfileId, SourceMode, StructurePolarity,
    SurfaceIntent,
};

#[derive(Deserialize, Serialize)]
pub struct CorpusManifest {
    pub schema: String,
    pub producer_state: String,
    pub inputs_dir: String,
    pub cases: Vec<CorpusCase>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct CorpusCase {
    pub id: String,
    pub input: String,
    pub source_hash_sha256: String,
    pub original_repo_path: String,
    pub source_mode: String,
    pub source_kind: String,
    pub operation: String,
    pub material_profile: String,
    pub tile_span_m: f32,
    pub relief_amplitude_m: f32,
    pub ao_distance_m: f32,
    pub roughness_prior: RoughnessPriorSpec,
    pub polarity: String,
    pub qualitative_invariants: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct RoughnessPriorSpec {
    pub baseline: f32,
    pub variation: f32,
}

pub fn intent_for_case(case: &CorpusCase) -> Result<SurfaceIntent, Box<dyn std::error::Error>> {
    let mut intent = profile_defaults(profile_id(&case.material_profile)?);
    intent.compute_backend = ComputeBackend::Cpu;
    intent.source_mode = source_mode(&case.source_mode)?;
    intent.structure_polarity = polarity(&case.polarity)?;
    intent.tile_span_m.x_m = case.tile_span_m;
    intent.tile_span_m.y_m = case.tile_span_m;
    intent.relief_amplitude_m = case.relief_amplitude_m;
    intent.ao_distance_m = case.ao_distance_m;
    intent.roughness_prior.baseline = case.roughness_prior.baseline;
    intent.roughness_prior.variation = case.roughness_prior.variation;
    Ok(intent)
}

fn profile_id(value: &str) -> Result<MaterialProfileId, Box<dyn std::error::Error>> {
    Ok(match value {
        "dry_bark" => MaterialProfileId::DryBark,
        "dry_wood" => MaterialProfileId::DryWood,
        "matte_stone" => MaterialProfileId::MatteStone,
        "matte_ground" => MaterialProfileId::MatteGround,
        "satin_plastic" => MaterialProfileId::SatinPlastic,
        "clean_metal" => MaterialProfileId::CleanMetal,
        "unclassified_generic" => MaterialProfileId::UnclassifiedGeneric,
        other => return Err(format!("unknown material_profile {other}").into()),
    })
}

fn source_mode(value: &str) -> Result<SourceMode, Box<dyn std::error::Error>> {
    Ok(match value {
        "albedo" => SourceMode::Albedo,
        "lit_capture" => SourceMode::LitCapture,
        "auto" => SourceMode::Auto,
        other => return Err(format!("unknown source_mode {other}").into()),
    })
}

fn polarity(value: &str) -> Result<StructurePolarity, Box<dyn std::error::Error>> {
    Ok(match value {
        "light_is_high" => StructurePolarity::LightIsHigh,
        "dark_is_high" => StructurePolarity::DarkIsHigh,
        "auto" => StructurePolarity::Auto,
        other => return Err(format!("unknown polarity {other}").into()),
    })
}
