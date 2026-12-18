use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};
use ts_rs::TS;

use crate::config::profiles::{profile_defaults, profile_values};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, TS, Default)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum ComputeBackend {
    #[default]
    Auto,
    Cpu,
    Gpu,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, TS, Default)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum DeriveEngine {
    #[default]
    Auto,
    Neural,
    Algorithmic,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, TS, Default)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum SourceMode {
    Albedo,
    LitCapture,
    #[default]
    Auto,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, TS, Default)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum MaterialProfileId {
    #[default]
    UnclassifiedGeneric,
    DryBark,
    DryWood,
    MatteStone,
    MatteGround,
    SatinPlastic,
    CleanMetal,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, TS, Default)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum MaterialSemantics {
    #[default]
    Dielectric,
    Conductor,
    Mixed,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, TS, Default)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum StructurePolarity {
    LightIsHigh,
    DarkIsHigh,
    #[default]
    Auto,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct PhysicalTileSpan {
    pub x_m: f32,
    pub y_m: f32,
}

impl Default for PhysicalTileSpan {
    fn default() -> Self {
        Self { x_m: 1.0, y_m: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct RoughnessPrior {
    pub baseline: f32,
    pub variation: f32,
}

impl Default for RoughnessPrior {
    fn default() -> Self {
        Self {
            baseline: 0.65,
            variation: 0.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct ExplicitMetallicMask {
    pub path: String,
    #[serde(default)]
    pub white_is_metal: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct SurfaceIntent {
    pub source_mode: SourceMode,
    pub material_profile: MaterialProfileId,
    pub material_semantics: MaterialSemantics,
    pub tile_span_m: PhysicalTileSpan,
    pub relief_amplitude_m: f32,
    pub structure_polarity: StructurePolarity,
    pub ao_distance_m: f32,
    pub roughness_prior: RoughnessPrior,
    pub metallic_mask: Option<ExplicitMetallicMask>,
    #[serde(default)]
    pub compute_backend: ComputeBackend,
    #[serde(default)]
    pub engine: DeriveEngine,
}

impl Default for SurfaceIntent {
    fn default() -> Self {
        profile_defaults(MaterialProfileId::UnclassifiedGeneric)
    }
}

impl SurfaceIntent {
    pub fn sanitized(&self) -> Self {
        let profile = profile_values(self.material_profile);
        Self {
            source_mode: self.source_mode,
            material_profile: self.material_profile,
            material_semantics: self.material_semantics,
            tile_span_m: PhysicalTileSpan {
                x_m: finite_clamp(self.tile_span_m.x_m, 0.02, 100.0, profile.tile_span_m.x_m),
                y_m: finite_clamp(self.tile_span_m.y_m, 0.02, 100.0, profile.tile_span_m.y_m),
            },
            relief_amplitude_m: finite_clamp(
                self.relief_amplitude_m,
                0.0,
                2.0,
                profile.relief_amplitude_m,
            ),
            structure_polarity: self.structure_polarity,
            ao_distance_m: finite_clamp(self.ao_distance_m, 0.001, 10.0, profile.ao_distance_m),
            roughness_prior: RoughnessPrior {
                baseline: finite_clamp(
                    self.roughness_prior.baseline,
                    0.02,
                    1.0,
                    profile.roughness_prior.baseline,
                ),
                variation: finite_clamp(
                    self.roughness_prior.variation,
                    0.0,
                    0.6,
                    profile.roughness_prior.variation,
                ),
            },
            metallic_mask: self.metallic_mask.clone(),
            compute_backend: self.compute_backend,
            engine: self.engine,
        }
    }

    pub fn fingerprint(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        hash_f32(self.tile_span_m.x_m, &mut hasher);
        hash_f32(self.tile_span_m.y_m, &mut hasher);
        hash_f32(self.relief_amplitude_m, &mut hasher);
        hash_f32(self.ao_distance_m, &mut hasher);
        hash_f32(self.roughness_prior.baseline, &mut hasher);
        hash_f32(self.roughness_prior.variation, &mut hasher);
        self.source_mode.hash(&mut hasher);
        self.material_profile.hash(&mut hasher);
        self.material_semantics.hash(&mut hasher);
        self.structure_polarity.hash(&mut hasher);
        self.compute_backend.hash(&mut hasher);
        self.engine.hash(&mut hasher);
        self.metallic_mask.hash(&mut hasher);
        hasher.finish()
    }
}

fn finite_clamp(value: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    }
}

fn hash_f32(value: f32, hasher: &mut impl Hasher) {
    value.to_bits().hash(hasher);
}
