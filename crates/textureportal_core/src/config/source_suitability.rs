// Path: crates/textureportal_core/src/config/source_suitability.rs
// Description: Source suitability evidence and per-map confidence records.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum SourceSuitabilityLevel {
    Sufficient,
    Limited,
    #[default]
    Insufficient,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct SourceEvidenceMetric {
    pub kind: String,
    pub level: SourceSuitabilityLevel,
    pub confidence: f32,
    pub value: f32,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct MapSourceSuitability {
    pub map: String,
    pub level: SourceSuitabilityLevel,
    pub confidence: f32,
    pub evidence: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct SourceSuitabilityReport {
    pub overall: SourceSuitabilityLevel,
    pub maps: Vec<MapSourceSuitability>,
    pub metrics: Vec<SourceEvidenceMetric>,
    pub warnings: Vec<String>,
}

impl Default for SourceSuitabilityReport {
    fn default() -> Self {
        Self {
            overall: SourceSuitabilityLevel::Insufficient,
            maps: Vec::new(),
            metrics: Vec::new(),
            warnings: vec!["source_suitability_not_evaluated".to_string()],
        }
    }
}

impl SourceSuitabilityReport {
    pub fn map_confidence(&self, map: &str) -> f32 {
        self.maps
            .iter()
            .find(|entry| entry.map == map)
            .map(|entry| entry.confidence)
            .unwrap_or(0.0)
    }

    pub fn metric_confidence(&self, kind: &str) -> f32 {
        self.metrics
            .iter()
            .find(|entry| entry.kind == kind)
            .map(|entry| entry.confidence)
            .unwrap_or(0.0)
    }
}

pub fn level_from_confidence(confidence: f32) -> SourceSuitabilityLevel {
    if confidence >= 0.72 {
        SourceSuitabilityLevel::Sufficient
    } else if confidence >= 0.38 {
        SourceSuitabilityLevel::Limited
    } else {
        SourceSuitabilityLevel::Insufficient
    }
}
