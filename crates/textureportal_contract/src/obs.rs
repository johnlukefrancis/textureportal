// Path: crates/textureportal_contract/src/obs.rs
// Description: App-wide observability log contract types.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum AppLogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "textureportal_contract.d.ts")]
pub enum AppLogSource {
    Rust,
    Ui,
}

/// A fully-sequenced log entry emitted by the backend logger.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct AppLogEntry {
    #[ts(type = "number")]
    pub seq: u64,
    #[ts(type = "number")]
    pub timestamp_ms: u64,
    pub level: AppLogLevel,
    pub source: AppLogSource,
    pub target: String,
    pub message: String,
    pub request_id: Option<String>,
    pub span_id: Option<String>,
    pub fields_json: Option<String>,
}

/// Frontend-originated log request (backend assigns seq, source, timestamp).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct AppLogRequest {
    pub level: AppLogLevel,
    pub target: String,
    pub message: String,
    pub request_id: Option<String>,
    pub span_id: Option<String>,
    pub fields_json: Option<String>,
}
