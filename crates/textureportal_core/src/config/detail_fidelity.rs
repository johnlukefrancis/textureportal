// Path: crates/textureportal_core/src/config/detail_fidelity.rs
// Description: Producer-side physical detail-fidelity evidence records.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct DetailBandRecord {
    pub band: String,
    pub wavelength_min_m: f32,
    pub wavelength_max_m: f32,
    pub accepted: bool,
    pub confidence: f32,
    #[serde(default)]
    pub supported_area: f32,
    pub slope_energy: f32,
    #[serde(default)]
    pub supported_slope_energy: f32,
    #[serde(default)]
    pub chroma_suppressed_area: f32,
    pub rejection_reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct DetailFidelityRecord {
    pub status: String,
    pub normal_map_confidence: f32,
    pub height_map_confidence: f32,
    pub ao_map_confidence: f32,
    pub roughness_map_confidence: f32,
    pub bands: Vec<DetailBandRecord>,
}

impl Default for DetailFidelityRecord {
    fn default() -> Self {
        Self {
            status: "not_evaluated".to_string(),
            normal_map_confidence: 0.0,
            height_map_confidence: 0.0,
            ao_map_confidence: 0.0,
            roughness_map_confidence: 0.0,
            bands: Vec::new(),
        }
    }
}
