// Path: src-tauri/src/lib/obs/run_log.rs
// Description: AppRunLogger: ring buffer, monotonic seq, writer thread, event emission.

use std::collections::VecDeque;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager};

use textureportal_contract::obs::{AppLogEntry, AppLogLevel, AppLogRequest, AppLogSource};

const RING_BUFFER_CAP: usize = 5000;
const EVENT_NAME: &str = "textureportal-log";

enum LogWriteCmd {
    Write(AppLogEntry),
}

struct LoggerInner {
    seq: AtomicU64,
    ring: Mutex<VecDeque<AppLogEntry>>,
    writer_tx: Sender<LogWriteCmd>,
    app: Mutex<Option<AppHandle>>,
    log_path: String,
}

#[derive(Clone)]
pub struct AppRunLogger {
    inner: Arc<LoggerInner>,
}

impl AppRunLogger {
    /// Create the logger. Spawns the writer thread.
    /// If file creation fails, logs to stderr and runs in degraded mode (no file persistence).
    pub fn new() -> Self {
        let (file_result, log_path) = match super::run_log_dir::create_run_log_file() {
            Ok((path, file)) => {
                let path_str = path.display().to_string();
                (Some(file), path_str)
            }
            Err(err) => {
                eprintln!("textureportal: run log init failed: {err}");
                (None, String::new())
            }
        };

        let (writer_tx, writer_rx) = mpsc::channel::<LogWriteCmd>();

        thread::Builder::new()
            .name("obs-log-writer".into())
            .spawn(move || {
                let mut file = file_result;
                // Block on recv(); EOF (sender dropped) exits the loop (ADR-009).
                while let Ok(cmd) = writer_rx.recv() {
                    match cmd {
                        LogWriteCmd::Write(entry) => {
                            if let Some(ref mut f) = file {
                                if let Ok(line) = serde_json::to_string(&entry) {
                                    let _ = writeln!(f, "{}", line);
                                    let _ = f.flush();
                                }
                            }
                        }
                    }
                }
            })
            .expect("failed to spawn obs-log-writer thread");

        Self {
            inner: Arc::new(LoggerInner {
                seq: AtomicU64::new(1),
                ring: Mutex::new(VecDeque::with_capacity(RING_BUFFER_CAP)),
                writer_tx,
                app: Mutex::new(None),
                log_path,
            }),
        }
    }

    /// Set the AppHandle once available (during .setup()).
    pub fn set_app_handle(&self, app: AppHandle) {
        if let Ok(mut guard) = self.inner.app.lock() {
            *guard = Some(app);
        }
    }

    /// Log from Rust code.
    pub fn log_rust(
        &self,
        level: AppLogLevel,
        target: &str,
        message: &str,
        request_id: Option<&str>,
        fields_json: Option<String>,
    ) {
        self.log_with_source(
            AppLogSource::Rust,
            level,
            target,
            message,
            request_id,
            fields_json,
        );
    }

    /// Log with an explicit source (Rust or UI).
    pub fn log_with_source(
        &self,
        source: AppLogSource,
        level: AppLogLevel,
        target: &str,
        message: &str,
        request_id: Option<&str>,
        fields_json: Option<String>,
    ) {
        let entry = self.build_entry(
            level,
            source,
            target,
            message,
            request_id,
            None,
            fields_json,
        );
        self.dispatch(entry);
    }

    /// Log from frontend (via Tauri command).
    pub fn log_from_frontend(&self, req: AppLogRequest) {
        let entry = self.build_entry(
            req.level,
            AppLogSource::Ui,
            &req.target,
            &req.message,
            req.request_id.as_deref(),
            req.span_id,
            req.fields_json,
        );
        self.dispatch(entry);
    }

    /// Return a snapshot of recent entries (up to max).
    pub fn snapshot(&self, max: u32) -> Vec<AppLogEntry> {
        let ring = self.inner.ring.lock().unwrap_or_else(|e| e.into_inner());
        let count = (max as usize).min(ring.len());
        ring.iter().rev().take(count).rev().cloned().collect()
    }

    /// Return the current run log file path.
    pub fn current_log_path(&self) -> String {
        self.inner.log_path.clone()
    }

    #[allow(clippy::too_many_arguments)]
    fn build_entry(
        &self,
        level: AppLogLevel,
        source: AppLogSource,
        target: &str,
        message: &str,
        request_id: Option<&str>,
        span_id: Option<String>,
        fields_json: Option<String>,
    ) -> AppLogEntry {
        let seq = self.inner.seq.fetch_add(1, Ordering::Relaxed);
        AppLogEntry {
            seq,
            timestamp_ms: now_ms(),
            level,
            source,
            target: target.to_string(),
            message: message.to_string(),
            request_id: request_id.map(|s| s.to_string()),
            span_id,
            fields_json,
        }
    }

    fn dispatch(&self, entry: AppLogEntry) {
        // Push to ring buffer
        if let Ok(mut ring) = self.inner.ring.lock() {
            if ring.len() >= RING_BUFFER_CAP {
                ring.pop_front();
            }
            ring.push_back(entry.clone());
        }

        // Emit to debug window if AppHandle is set and debug window exists
        if let Ok(guard) = self.inner.app.lock() {
            if let Some(ref app) = *guard {
                if app.get_webview_window("debug").is_some() {
                    let _ = app.emit(EVENT_NAME, &entry);
                }
            }
        }

        // Send to writer thread
        let _ = self.inner.writer_tx.send(LogWriteCmd::Write(entry));
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
