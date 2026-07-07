// Path: crates/textureportal_core/src/analysis/mod.rs
// Description: Analysis module exports.

mod lighting;
pub mod source;
pub mod suitability;
mod suitability_metrics;
pub mod tileability;

pub use source::{analyze_source, resolve_effective_intent, SourceAnalysis};
pub use suitability::evaluate_source_suitability;
pub use tileability::{analyze_tileability, TileabilityReport};
