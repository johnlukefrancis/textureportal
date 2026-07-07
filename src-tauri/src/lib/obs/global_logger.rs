// Path: src-tauri/src/lib/obs/global_logger.rs
// Description: OnceLock global logger hook for modules without Tauri state injection.

use std::sync::OnceLock;

use super::AppRunLogger;

static GLOBAL_LOGGER: OnceLock<AppRunLogger> = OnceLock::new();

/// Install the global logger. Must be called once during app startup,
/// before background work spawns.
pub fn install_global_logger(logger: AppRunLogger) {
    let _ = GLOBAL_LOGGER.set(logger);
}
