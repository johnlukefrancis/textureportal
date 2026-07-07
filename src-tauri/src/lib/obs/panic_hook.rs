// Path: src-tauri/src/lib/obs/panic_hook.rs
// Description: Panic hook that captures panics as error log entries.

use std::sync::OnceLock;

use textureportal_contract::obs::AppLogLevel;

use super::run_log::AppRunLogger;

static LOGGER: OnceLock<AppRunLogger> = OnceLock::new();

/// Install the panic hook. Must be called after logger creation.
pub fn install_panic_hook(logger: AppRunLogger) {
    let _ = LOGGER.set(logger);

    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = match info.payload().downcast_ref::<&str>() {
            Some(msg) => msg.to_string(),
            None => match info.payload().downcast_ref::<String>() {
                Some(msg) => msg.clone(),
                None => "unknown panic".to_string(),
            },
        };

        let location = info
            .location()
            .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()));

        let fields = serde_json::json!({
            "panic_location": location,
            "backtrace": format!("{}", std::backtrace::Backtrace::force_capture()),
        });

        if let Some(logger) = LOGGER.get() {
            logger.log_rust(
                AppLogLevel::Error,
                "panic",
                &message,
                None,
                Some(fields.to_string()),
            );
        }

        prev(info);
    }));
}
