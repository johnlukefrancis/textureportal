// Path: crates/textureportal_core/src/config/effective_intent.rs
// Description: Effective resolved surface intent contract.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::options::{
    ComputeBackend, ExplicitMetallicMask, MaterialProfileId, MaterialSemantics, PhysicalTileSpan,
    RoughnessPrior,
};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum EffectiveSourceMode {
    Albedo,
    LitCapture,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum EffectiveStructurePolarity {
    LightIsHigh,
    DarkIsHigh,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum BackendExecution {
    Cpu,
    Hybrid,
    Gpu,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct StructurePolarityCandidate {
    pub polarity: EffectiveStructurePolarity,
    pub score: f32,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct MaterialProfileValues {
    pub id: MaterialProfileId,
    pub tile_span_m: PhysicalTileSpan,
    pub relief_amplitude_m: f32,
    pub ao_distance_m: f32,
    pub roughness_prior: RoughnessPrior,
    pub default_semantics: MaterialSemantics,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct EffectiveSurfaceIntent {
    pub algorithm_version: String,
    pub profile_version: String,
    pub source_mode: EffectiveSourceMode,
    pub source_confidence: f32,
    pub source_assumptions: Vec<String>,
    pub material_profile: MaterialProfileValues,
    pub profile_default_overrides: Vec<String>,
    pub material_semantics: MaterialSemantics,
    pub structure_polarity: EffectiveStructurePolarity,
    pub polarity_confidence: f32,
    pub polarity_candidates: Vec<StructurePolarityCandidate>,
    pub metallic_mask: Option<ExplicitMetallicMask>,
    pub compute_backend: BackendExecution,
    pub requested_compute_backend: ComputeBackend,
    pub executed_compute_backend: BackendExecution,
    pub gpu_accelerated_ops: Vec<String>,
    pub cpu_fallback_ops: Vec<String>,
    pub gpu_fallback: bool,
    pub warnings: Vec<String>,
}

impl EffectiveSurfaceIntent {
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
            || self.source_confidence < 0.65
            || self.polarity_confidence < 0.65
    }
}
