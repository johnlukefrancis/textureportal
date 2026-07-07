// Path: crates/textureportal_cli/src/logger.rs
// Description: Synchronous NDJSON logger for headless CLI runs.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use textureportal_contract::obs::{AppLogEntry, AppLogLevel, AppLogSource};

pub struct CliLogger {
    seq: AtomicU64,
    file: File,
    path: PathBuf,
}

impl CliLogger {
    pub fn create(log_dir: Option<&Path>) -> Result<Self> {
        let dir = match log_dir {
            Some(path) => path.to_path_buf(),
            None => std::env::var("TEXTUREPORTAL_LOG_DIR")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("logs")),
        };
        fs::create_dir_all(&dir)
            .with_context(|| format!("failed to create log dir {}", dir.display()))?;
        let path = dir.join(format!(
            "tp_cli_run_{}_{}.ndjson",
            now_ms(),
            std::process::id()
        ));
        let file = File::create(&path)
            .with_context(|| format!("failed to create CLI run log {}", path.display()))?;
        let latest_path = dir.join("run_latest.txt");
        fs::write(&latest_path, format!("{}\n", path.display())).with_context(|| {
            format!(
                "failed to write CLI run log pointer {}",
                latest_path.display()
            )
        })?;

        Ok(Self {
            seq: AtomicU64::new(1),
            file,
            path,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn log_rust(
        &mut self,
        level: AppLogLevel,
        target: &str,
        message: &str,
        request_id: Option<&str>,
        fields_json: Option<String>,
    ) {
        let entry = AppLogEntry {
            seq: self.seq.fetch_add(1, Ordering::Relaxed),
            timestamp_ms: now_ms(),
            level,
            source: AppLogSource::Rust,
            target: target.to_string(),
            message: message.to_string(),
            request_id: request_id.map(str::to_string),
            span_id: None,
            fields_json,
        };
        if let Ok(line) = serde_json::to_string(&entry) {
            let _ = writeln!(self.file, "{line}");
            let _ = self.file.flush();
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}
