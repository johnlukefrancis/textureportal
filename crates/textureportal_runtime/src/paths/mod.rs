// Path: crates/textureportal_runtime/src/paths/mod.rs
// Description: Shared path mapping and output resolution exports.

pub mod contract;
pub mod mapping;
pub mod mapping_utils;

pub use mapping_utils::{env_with_legacy, normalize_unc_for_io};
