// Path: crates/textureportal_core/src/config/quality.rs
// Description: Map quality statistics, verdicts, and metadata sidecar types.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::detail_fidelity::DetailFidelityRecord;
use crate::config::effective_intent::EffectiveSurfaceIntent;
use crate::config::options::{MaterialProfileId, SurfaceIntent};
use crate::config::source_suitability::SourceSuitabilityReport;
use crate::config::stats::DeriveTimings;

pub const MATERIAL_FIDELITY_BENCHMARK_VERSION: &str = "material_fidelity_benchmark_v1";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum QualitySeverity {
    Warn,
    Fail,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum QualityVerdict {
    Pass,
    Warn,
    Fail,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct QualityIssue {
    pub code: String,
    pub severity: QualitySeverity,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct ChannelStats {
    pub min: f32,
    pub max: f32,
    pub mean: f32,
    pub zero_pct: f32,
    pub full_pct: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct MapStats {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub color_space: String,
    pub bit_depth: u8,
    pub content_hash: String,
    pub channels: Vec<ChannelStats>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct NormalStats {
    pub min_len: f32,
    pub max_len: f32,
    pub mean_len: f32,
    pub mean_tilt_deg: f32,
    pub max_tilt_deg: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct DeriveQuality {
    pub verdict: QualityVerdict,
    pub issues: Vec<QualityIssue>,
    pub maps: Vec<MapStats>,
    pub normal: NormalStats,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct ArtifactIntegrityRecord {
    pub verdict: QualityVerdict,
    pub validation: String,
    pub issues: Vec<QualityIssue>,
    pub maps: Vec<MapStats>,
    pub normal: NormalStats,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct ConfidenceRecord {
    pub source: f32,
    pub polarity: f32,
    pub structure: f32,
    pub ao: f32,
    pub roughness: f32,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct RendererWitnessRecord {
    pub name: String,
    pub renderer: String,
    pub status: String,
    pub benchmark_case: Option<String>,
    pub render_hash: Option<String>,
    pub error_summary: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct MaterialFidelityRecord {
    pub benchmark_version: String,
    pub status: String,
    pub verdict: QualityVerdict,
    pub issues: Vec<QualityIssue>,
    pub renderer_witnesses: Vec<RendererWitnessRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct MaterialMetadataSidecar {
    pub schema: String,
    pub input_path: String,
    pub input_identity: String,
    pub requested_intent: SurfaceIntent,
    pub effective_intent: EffectiveSurfaceIntent,
    pub neutral_height: f32,
    pub height_relief_amplitude_m: f32,
    pub normal_convention: String,
    pub maps: Vec<MapStats>,
    pub normal: NormalStats,
    pub quality: DeriveQuality,
    pub pre_encode_quality: DeriveQuality,
    pub artifact_integrity: ArtifactIntegrityRecord,
    pub material_fidelity: MaterialFidelityRecord,
    #[serde(default)]
    pub source_suitability: SourceSuitabilityReport,
    #[serde(default)]
    pub detail_fidelity: DetailFidelityRecord,
    pub confidence: ConfidenceRecord,
    pub timings: DeriveTimings,
}

impl ArtifactIntegrityRecord {
    pub fn from_quality(quality: &DeriveQuality, validation: impl Into<String>) -> Self {
        Self {
            verdict: quality.verdict,
            validation: validation.into(),
            issues: quality.issues.clone(),
            maps: quality.maps.clone(),
            normal: quality.normal.clone(),
        }
    }
}

impl MaterialFidelityRecord {
    pub fn not_benchmarked(effective_intent: &EffectiveSurfaceIntent) -> Self {
        let mut issues = vec![QualityIssue {
            code: "material_fidelity_not_benchmarked".to_string(),
            severity: QualitySeverity::Fail,
            message: "Material fidelity requires the versioned oracle benchmark and production renderer witnesses.".to_string(),
        }];
        if effective_intent.material_profile.id == MaterialProfileId::UnclassifiedGeneric {
            issues.push(QualityIssue {
                code: "material_intent_unconfirmed".to_string(),
                severity: QualitySeverity::Fail,
                message:
                    "Generic unclassified material intent cannot receive a material-fidelity pass."
                        .to_string(),
            });
        }
        if effective_intent.polarity_confidence < 0.65 {
            issues.push(QualityIssue {
                code: "height_polarity_unverified".to_string(),
                severity: QualitySeverity::Fail,
                message:
                    "Height polarity is unresolved without reference evidence or confirmation."
                        .to_string(),
            });
        }
        Self {
            benchmark_version: MATERIAL_FIDELITY_BENCHMARK_VERSION.to_string(),
            status: "not_benchmarked".to_string(),
            verdict: QualityVerdict::Fail,
            issues,
            renderer_witnesses: Vec::new(),
        }
    }
}

impl ConfidenceRecord {
    pub fn from_effective_intent(effective_intent: &EffectiveSurfaceIntent) -> Self {
        let generic_profile =
            effective_intent.material_profile.id == MaterialProfileId::UnclassifiedGeneric;
        let mut reasons = Vec::new();
        if generic_profile {
            reasons.push("material_profile_unclassified_generic".to_string());
        }
        if effective_intent.polarity_confidence < 0.65 {
            reasons.push("height_polarity_requires_confirmation_or_reference".to_string());
        }
        if effective_intent.source_confidence < 0.65 {
            reasons.push("source_interpretation_low_confidence".to_string());
        }
        let structure = if generic_profile {
            0.3
        } else if effective_intent.polarity_confidence < 0.65 {
            0.45
        } else {
            0.62
        };
        let prior_confidence = if generic_profile { 0.25 } else { 0.55 };
        Self {
            source: effective_intent.source_confidence,
            polarity: effective_intent.polarity_confidence,
            structure,
            ao: prior_confidence,
            roughness: prior_confidence,
            reasons,
        }
    }
}
