// Path: crates/textureportal_contract/src/pipeline.rs
// Description: Pipeline contract re-exports.

/// Re-export contract types from the crate root so call sites stay on
/// `textureportal_contract::pipeline::*` even though ts-rs uses a separate
/// `pipeline_types.rs` module for build-time export.
pub use crate::pipeline_types::*;
