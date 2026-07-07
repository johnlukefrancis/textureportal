// Path: crates/textureportal_contract/src/lib.rs
// Description: Core IPC and observability contract exports.

pub mod obs;
pub mod pipeline;
mod pipeline_env;
mod pipeline_types;

pub use obs::{AppLogEntry, AppLogLevel, AppLogRequest, AppLogSource};

pub use pipeline::{
    EnvSnapshot, GenerateMapsResponse, IoPath, OutputPaths, OutputPathsIo, PathDebugPayload,
    SavePayload, StatusPayload, StatusState, TileabilityReport,
};
