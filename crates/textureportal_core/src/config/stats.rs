// Path: crates/textureportal_core/src/config/stats.rs
// Description: Derive stats and timings structures.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::detail_fidelity::DetailFidelityRecord;
use crate::config::effective_intent::EffectiveSurfaceIntent;
use crate::config::quality::DeriveQuality;
use crate::config::source_suitability::SourceSuitabilityReport;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct DeriveTimings {
    #[ts(type = "number")]
    pub load_ms: u64,
    #[ts(type = "number")]
    pub source_ms: u64,
    #[ts(type = "number")]
    pub structure_ms: u64,
    #[ts(type = "number")]
    pub height_ms: u64,
    #[ts(type = "number")]
    pub normal_ms: u64,
    #[ts(type = "number")]
    pub ao_ms: u64,
    #[ts(type = "number")]
    pub roughness_ms: u64,
    #[ts(type = "number")]
    pub metallic_ms: u64,
    #[ts(type = "number")]
    pub quality_ms: u64,
    #[ts(type = "number")]
    pub pack_ms: u64,
    #[ts(type = "number")]
    pub save_base_ms: u64,
    #[ts(type = "number")]
    pub save_normal_ms: u64,
    #[ts(type = "number")]
    pub save_ao_ms: u64,
    #[ts(type = "number")]
    pub save_roughness_ms: u64,
    #[ts(type = "number")]
    pub save_metallic_ms: u64,
    #[ts(type = "number")]
    pub save_orm_ms: u64,
    #[ts(type = "number")]
    pub save_height_ms: u64,
    #[ts(type = "number")]
    pub save_metadata_ms: u64,
    #[ts(type = "number")]
    pub save_wall_ms: u64,
    #[ts(type = "number")]
    pub total_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct DeriveStats {
    pub width: usize,
    pub height: usize,
    pub base_color_preserved: bool,
    pub effective_intent: EffectiveSurfaceIntent,
    pub quality: DeriveQuality,
    pub source_suitability: SourceSuitabilityReport,
    pub detail_fidelity: DetailFidelityRecord,
    pub timings: DeriveTimings,
}
