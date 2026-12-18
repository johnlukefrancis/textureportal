use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use reqwest::header::{CONTENT_LENGTH, CONTENT_RANGE, RANGE};
use reqwest::StatusCode;
use sha2::{Digest, Sha256};
use tauri::Emitter;
use textureportal_contract::obs::AppLogLevel;
use textureportal_contract::pipeline::{ModelDownloadPhase, ModelDownloadState};
use textureportal_core::neural::weights::{
    neural_runtime_status, resolve_model_download_url, resolve_model_install_dir,
    MODEL_DISPLAY_NAME, MODEL_EXPECTED_BYTES, MODEL_FILE_NAME, MODEL_SHA256,
};

use crate::obs::AppRunLogger;
use crate::ui;

const MODEL_DOWNLOAD_EVENT: &str = "textureportal-model-download";
const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(150);
const CHUNK_SIZE: usize = 256 * 1024;

struct DownloadInner {
    state: ModelDownloadState,
    in_flight: bool,
}

#[derive(Clone)]
pub struct ModelDownloadManager {
    inner: Arc<Mutex<DownloadInner>>,
}

struct InFlightGuard {
    inner: Arc<Mutex<DownloadInner>>,
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.in_flight = false;
        }
    }
}

struct DownloadFileLock {
    _file: File,
    path: PathBuf,
}

impl DownloadFileLock {
    fn acquire(final_path: &Path) -> Result<Self, String> {
        let mut os = final_path.as_os_str().to_os_string();
        os.push(".lock");
        let path = PathBuf::from(os);
        #[cfg(target_os = "windows")]
        let file = {
            use std::os::windows::fs::OpenOptionsExt;
            OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .share_mode(0)
                .open(&path)
                .map_err(|_| "another TexturePortal window is already downloading the neural model".to_string())?
        };
        #[cfg(not(target_os = "windows"))]
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| "another TexturePortal window is already downloading the neural model".to_string())?;
        Ok(Self { _file: file, path })
    }
}

impl Drop for DownloadFileLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

impl ModelDownloadManager {
    pub fn new() -> Self {
        let initial = compute_initial_state();
        Self {
            inner: Arc::new(Mutex::new(DownloadInner {
                state: initial,
                in_flight: false,
            })),
        }
    }

    pub fn snapshot(&self) -> ModelDownloadState {
        let Ok(mut guard) = self.inner.lock() else {
            return compute_initial_state();
        };
        if !guard.in_flight && guard.state.phase != ModelDownloadPhase::Ready {
            let status = neural_runtime_status();
            if status.available {
                guard.state = ready_state(status.model_path);
            }
        }
        guard.state.clone()
    }

    pub fn maybe_auto_start(&self, app: tauri::AppHandle, logger: AppRunLogger) {
        if is_auto_download_disabled() {
            logger.log_rust(
                AppLogLevel::Info,
                "model.download.skip",
                "auto_download_disabled",
                None,
                None,
            );
            return;
        }
        let current = self.snapshot();
        if current.phase == ModelDownloadPhase::Missing {
            let _ = self.start_download(app, logger);
        }
    }

    pub fn start_download(&self, app: tauri::AppHandle, logger: AppRunLogger) -> ModelDownloadState {
        let status = neural_runtime_status();
        if status.available {
            let ready = ready_state(status.model_path);
            self.set_and_emit(&app, ready.clone());
            return ready;
        }
        if status.ort_path.is_none() {
            let failed = ModelDownloadState {
                phase: ModelDownloadPhase::Failed,
                model_name: MODEL_DISPLAY_NAME.to_string(),
                bytes_downloaded: 0,
                bytes_total: MODEL_EXPECTED_BYTES,
                percent: 0,
                error: Some(status.detail),
                target_path: None,
            };
            self.set_and_emit(&app, failed.clone());
            return failed;
        }

        let target_dir = match resolve_model_install_dir() {
            Some(dir) => dir,
            None => {
                let failed = ModelDownloadState {
                    phase: ModelDownloadPhase::Failed,
                    model_name: MODEL_DISPLAY_NAME.to_string(),
                    bytes_downloaded: 0,
                    bytes_total: MODEL_EXPECTED_BYTES,
                    percent: 0,
                    error: Some("unable to resolve local app data directory for model storage".to_string()),
                    target_path: None,
                };
                self.set_and_emit(&app, failed.clone());
                return failed;
            }
        };

        let final_path = target_dir.join(MODEL_FILE_NAME);
        let starting = {
            let Ok(mut guard) = self.inner.lock() else {
                return compute_initial_state();
            };
            if guard.in_flight {
                return guard.state.clone();
            }
            guard.in_flight = true;
            let partial = existing_part_len(&part_path_for(&final_path));
            let state = ModelDownloadState {
                phase: ModelDownloadPhase::Downloading,
                model_name: MODEL_DISPLAY_NAME.to_string(),
                bytes_downloaded: partial,
                bytes_total: MODEL_EXPECTED_BYTES,
                percent: compute_percent(partial, MODEL_EXPECTED_BYTES),
                error: None,
                target_path: Some(final_path.to_string_lossy().to_string()),
            };
            guard.state = state.clone();
            state
        };

        let _ = app.emit(MODEL_DOWNLOAD_EVENT, &starting);

        let manager = self.clone();
        let worker_app = app.clone();
        let url = resolve_model_download_url();
        let spawn_result = std::thread::Builder::new()
            .name("tp-model-download".to_string())
            .spawn(move || {
                let _guard = InFlightGuard {
                    inner: manager.inner.clone(),
                };
                manager.run_download_worker(worker_app, logger, url, final_path);
            });

        if let Err(err) = spawn_result {
            if let Ok(mut guard) = self.inner.lock() {
                guard.in_flight = false;
            }
            let failed = ModelDownloadState {
                phase: ModelDownloadPhase::Failed,
                model_name: MODEL_DISPLAY_NAME.to_string(),
                bytes_downloaded: 0,
                bytes_total: MODEL_EXPECTED_BYTES,
                percent: 0,
                error: Some(format!("failed to start download thread: {err}")),
                target_path: None,
            };
            self.set_and_emit(&app, failed.clone());
            return failed;
        }

        starting
    }

    fn set_and_emit(&self, app: &tauri::AppHandle, state: ModelDownloadState) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.state = state.clone();
        }
        let _ = app.emit(MODEL_DOWNLOAD_EVENT, &state);
    }

    fn run_download_worker(
        &self,
        app: tauri::AppHandle,
        logger: AppRunLogger,
        url: String,
        final_path: PathBuf,
    ) {
        logger.log_rust(
            AppLogLevel::Info,
            "model.download.start",
            "download_start",
            None,
            Some(
                serde_json::json!({
                    "url": url,
                    "target_path": final_path.to_string_lossy(),
                })
                .to_string(),
            ),
        );

        let start = Instant::now();
        match self.download_and_verify(&app, &url, &final_path) {
            Ok(total_bytes) => {
                let ready = ModelDownloadState {
                    phase: ModelDownloadPhase::Ready,
                    model_name: MODEL_DISPLAY_NAME.to_string(),
                    bytes_downloaded: total_bytes,
                    bytes_total: total_bytes,
                    percent: 100,
                    error: None,
                    target_path: Some(final_path.to_string_lossy().to_string()),
                };
                self.set_and_emit(&app, ready);
                logger.log_rust(
                    AppLogLevel::Info,
                    "model.download.complete",
                    "download_complete",
                    None,
                    Some(
                        serde_json::json!({
                            "bytes": total_bytes,
                            "duration_ms": start.elapsed().as_millis() as u64,
                            "target_path": final_path.to_string_lossy(),
                        })
                        .to_string(),
                    ),
                );
                ui::show_toast(&app, "Neural engine ready");
            }
            Err(err) => {
                let bytes_downloaded = existing_part_len(&part_path_for(&final_path));
                let failed = ModelDownloadState {
                    phase: ModelDownloadPhase::Failed,
                    model_name: MODEL_DISPLAY_NAME.to_string(),
                    bytes_downloaded,
                    bytes_total: MODEL_EXPECTED_BYTES,
                    percent: compute_percent(bytes_downloaded, MODEL_EXPECTED_BYTES),
                    error: Some(err.clone()),
                    target_path: Some(final_path.to_string_lossy().to_string()),
                };
                self.set_and_emit(&app, failed);
                logger.log_rust(
                    AppLogLevel::Warn,
                    "model.download.error",
                    "download_failed",
                    None,
                    Some(serde_json::json!({ "error": err }).to_string()),
                );
            }
        }
    }

    fn download_and_verify(
        &self,
        app: &tauri::AppHandle,
        url: &str,
        final_path: &Path,
    ) -> Result<u64, String> {
        let Some(parent) = final_path.parent() else {
            return Err("invalid model destination path".to_string());
        };
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create model directory {}: {e}", parent.display()))?;

        let _lock = DownloadFileLock::acquire(final_path)?;

        if fs::metadata(final_path)
            .map(|m| m.is_file() && m.len() == MODEL_EXPECTED_BYTES)
            .unwrap_or(false)
        {
            return Ok(MODEL_EXPECTED_BYTES);
        }

        let part_path = part_path_for(final_path);
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(20))
            .user_agent(format!("TexturePortal/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| format!("failed to initialize HTTP client: {e}"))?;

        let mut existing = existing_part_len(&part_path);
        if existing >= MODEL_EXPECTED_BYTES {
            let _ = fs::remove_file(&part_path);
            existing = 0;
        }

        let mut response = send_download_request(&client, url, existing)?;
        let mut valid_resume = response.status() == StatusCode::PARTIAL_CONTENT
            && existing > 0
            && is_valid_content_range(&response, existing, MODEL_EXPECTED_BYTES);

        if response.status() == StatusCode::RANGE_NOT_SATISFIABLE
            || (response.status() == StatusCode::PARTIAL_CONTENT && !valid_resume)
        {
            let _ = fs::remove_file(&part_path);
            existing = 0;
            response = send_download_request(&client, url, 0)?;
            valid_resume = false;
        }

        let status = response.status();
        let (append_mode, mut downloaded) = if valid_resume {
            (true, existing)
        } else if status.is_success() {
            if let Some(len) = parse_content_length(&response) {
                if len != MODEL_EXPECTED_BYTES {
                    return Err(format!(
                        "unexpected model size from server ({len} bytes, expected {MODEL_EXPECTED_BYTES})"
                    ));
                }
            }
            (false, 0u64)
        } else {
            return Err(format!("model server returned HTTP {}", status.as_u16()));
        };

        let file = if append_mode {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(&part_path)
                .map_err(|e| format!("failed to open partial model file: {e}"))?
        } else {
            File::create(&part_path)
                .map_err(|e| format!("failed to create partial model file: {e}"))?
        };
        let mut writer = BufWriter::with_capacity(CHUNK_SIZE, file);
        let mut buf = vec![0u8; CHUNK_SIZE];
        let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;

        loop {
            let n = response
                .read(&mut buf)
                .map_err(|e| format!("network read error while downloading model: {e}"))?;
            if n == 0 {
                break;
            }
            let next_total = downloaded.saturating_add(n as u64);
            if next_total > MODEL_EXPECTED_BYTES {
                drop(writer);
                let _ = fs::remove_file(&part_path);
                return Err("model stream exceeded expected byte size".to_string());
            }
            writer
                .write_all(&buf[..n])
                .map_err(|e| format!("disk write error while saving model: {e}"))?;
            downloaded = next_total;

            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                last_emit = Instant::now();
                self.set_and_emit(
                    app,
                    ModelDownloadState {
                        phase: ModelDownloadPhase::Downloading,
                        model_name: MODEL_DISPLAY_NAME.to_string(),
                        bytes_downloaded: downloaded,
                        bytes_total: MODEL_EXPECTED_BYTES,
                        percent: compute_percent(downloaded, MODEL_EXPECTED_BYTES),
                        error: None,
                        target_path: Some(final_path.to_string_lossy().to_string()),
                    },
                );
            }
        }

        writer
            .flush()
            .map_err(|e| format!("failed to flush model file: {e}"))?;
        let inner_file = writer
            .into_inner()
            .map_err(|e| format!("failed to finalize model writer: {e}"))?;
        inner_file
            .sync_all()
            .map_err(|e| format!("failed to sync model file to disk: {e}"))?;
        drop(inner_file);

        let actual_len = existing_part_len(&part_path);
        if actual_len != MODEL_EXPECTED_BYTES {
            return Err(format!(
                "incomplete model download ({actual_len} of {MODEL_EXPECTED_BYTES} bytes)"
            ));
        }

        self.set_and_emit(
            app,
            ModelDownloadState {
                phase: ModelDownloadPhase::Verifying,
                model_name: MODEL_DISPLAY_NAME.to_string(),
                bytes_downloaded: actual_len,
                bytes_total: MODEL_EXPECTED_BYTES,
                percent: 100,
                error: None,
                target_path: Some(final_path.to_string_lossy().to_string()),
            },
        );

        let digest = compute_file_sha256(&part_path)?;
        if !digest.eq_ignore_ascii_case(MODEL_SHA256) {
            let _ = fs::remove_file(&part_path);
            return Err(format!(
                "model checksum mismatch (got {}, expected {})",
                &digest[..12.min(digest.len())],
                &MODEL_SHA256[..12]
            ));
        }

        if final_path.exists() {
            fs::remove_file(final_path)
                .map_err(|e| format!("failed to replace previous model file: {e}"))?;
        }
        fs::rename(&part_path, final_path)
            .map_err(|e| format!("failed to install verified model file: {e}"))?;

        Ok(actual_len)
    }
}

fn send_download_request(
    client: &reqwest::blocking::Client,
    url: &str,
    resume_from: u64,
) -> Result<reqwest::blocking::Response, String> {
    let mut req = client.get(url);
    if resume_from > 0 {
        req = req.header(RANGE, format!("bytes={resume_from}-"));
    }
    req.send()
        .map_err(|e| format!("unable to reach model host: {e}"))
}

fn parse_content_length(response: &reqwest::blocking::Response) -> Option<u64> {
    response
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
}

fn is_valid_content_range(
    response: &reqwest::blocking::Response,
    expected_start: u64,
    expected_total: u64,
) -> bool {
    let Some(raw) = response.headers().get(CONTENT_RANGE).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some(rest) = raw.strip_prefix("bytes ") else {
        return false;
    };
    let Some((range_part, total_part)) = rest.split_once('/') else {
        return false;
    };
    let Some((start_str, end_str)) = range_part.split_once('-') else {
        return false;
    };
    let Ok(start) = start_str.parse::<u64>() else {
        return false;
    };
    let Ok(end) = end_str.parse::<u64>() else {
        return false;
    };
    let Ok(total) = total_part.parse::<u64>() else {
        return false;
    };
    start == expected_start && total == expected_total && end.saturating_add(1) == expected_total
}

fn compute_file_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("failed to reopen model for verification: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("failed reading model during verification: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let bytes = hasher.finalize();
    let mut hex = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok(hex)
}

fn part_path_for(final_path: &Path) -> PathBuf {
    let mut os = final_path.as_os_str().to_os_string();
    os.push(".part");
    PathBuf::from(os)
}

fn existing_part_len(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

fn compute_percent(downloaded: u64, total: u64) -> u8 {
    if total == 0 {
        return 0;
    }
    ((downloaded.saturating_mul(100)) / total).min(100) as u8
}

fn ready_state(model_path: Option<String>) -> ModelDownloadState {
    let size = model_path
        .as_deref()
        .and_then(|p| fs::metadata(p).ok())
        .map(|m| m.len())
        .unwrap_or(MODEL_EXPECTED_BYTES);
    ModelDownloadState {
        phase: ModelDownloadPhase::Ready,
        model_name: MODEL_DISPLAY_NAME.to_string(),
        bytes_downloaded: size,
        bytes_total: size,
        percent: 100,
        error: None,
        target_path: model_path,
    }
}

fn compute_initial_state() -> ModelDownloadState {
    let status = neural_runtime_status();
    if status.available {
        return ready_state(status.model_path);
    }
    if status.ort_path.is_none() {
        return ModelDownloadState {
            phase: ModelDownloadPhase::Failed,
            model_name: MODEL_DISPLAY_NAME.to_string(),
            bytes_downloaded: 0,
            bytes_total: MODEL_EXPECTED_BYTES,
            percent: 0,
            error: Some(status.detail),
            target_path: None,
        };
    }
    let target = resolve_model_install_dir().map(|dir| dir.join(MODEL_FILE_NAME));
    let downloaded = target
        .as_ref()
        .map(|p| existing_part_len(&part_path_for(p)))
        .unwrap_or(0);
    ModelDownloadState {
        phase: ModelDownloadPhase::Missing,
        model_name: MODEL_DISPLAY_NAME.to_string(),
        bytes_downloaded: downloaded,
        bytes_total: MODEL_EXPECTED_BYTES,
        percent: compute_percent(downloaded, MODEL_EXPECTED_BYTES),
        error: None,
        target_path: target.map(|p| p.to_string_lossy().to_string()),
    }
}

fn is_auto_download_disabled() -> bool {
    std::env::var("TEXTUREPORTAL_MODEL_AUTO_DOWNLOAD")
        .ok()
        .map(|raw| {
            matches!(
                raw.trim().to_ascii_lowercase().as_str(),
                "0" | "false" | "off" | "no"
            )
        })
        .unwrap_or(false)
}
