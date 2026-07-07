// Path: src-tauri/src/lib/queues/save.rs
// Description: Background save queue for pending output writes.

use std::collections::{hash_map::Entry, HashMap, VecDeque};
use std::hash::Hash;
use std::sync::mpsc::{self, Sender};
use std::thread;

use tauri::{AppHandle, Emitter};

use crate::obs::AppRunLogger;
use crate::ui;
use textureportal_contract::obs::AppLogLevel;
use textureportal_contract::pipeline::{SavePayload, StatusPayload, StatusState};
use textureportal_core::{save_pending, PendingSave};

#[derive(Clone)]
pub struct SaveQueue {
    sender: Sender<SaveJob>,
    logger: AppRunLogger,
}

struct SaveJob {
    app: AppHandle,
    input_path: String,
    output_dir: String,
    request_id: String,
    pending: PendingSave,
    toast_message: Option<String>,
}

impl SaveQueue {
    pub fn new(logger: AppRunLogger) -> Self {
        let (sender, receiver) = mpsc::channel::<SaveJob>();
        let thread_logger = logger.clone();
        thread::spawn(move || {
            let mut order: VecDeque<String> = VecDeque::new();
            let mut pending_by_output: HashMap<String, SaveJob> = HashMap::new();

            while let Ok(job) = receiver.recv() {
                enqueue_coalesced(&thread_logger, &mut order, &mut pending_by_output, job);
                while let Ok(job) = receiver.try_recv() {
                    enqueue_coalesced(&thread_logger, &mut order, &mut pending_by_output, job);
                }

                while let Some(output_dir) = order.pop_front() {
                    let Some(job) = pending_by_output.remove(&output_dir) else {
                        continue;
                    };
                    run_save(&thread_logger, job);

                    while let Ok(job) = receiver.try_recv() {
                        enqueue_coalesced(&thread_logger, &mut order, &mut pending_by_output, job);
                    }
                }
            }
        });

        Self { sender, logger }
    }

    pub fn enqueue(
        &self,
        app: AppHandle,
        input_path: String,
        output_dir: String,
        request_id: String,
        pending: PendingSave,
        toast_message: Option<String>,
    ) {
        self.logger.log_rust(
            AppLogLevel::Info,
            "save_queue.enqueue",
            "enqueue",
            Some(&request_id),
            Some(serde_json::json!({"output_dir": &output_dir}).to_string()),
        );
        let _ = self.sender.send(SaveJob {
            app,
            input_path,
            output_dir,
            request_id,
            pending,
            toast_message,
        });
    }
}

fn enqueue_coalesced(
    logger: &AppRunLogger,
    order: &mut VecDeque<String>,
    pending_by_output: &mut HashMap<String, SaveJob>,
    job: SaveJob,
) {
    let output_dir = job.output_dir.clone();
    let new_request_id = job.request_id.clone();
    let replaced = upsert_ordered(order, pending_by_output, output_dir.clone(), job);
    if let Some(replaced_job) = replaced {
        logger.log_rust(
            AppLogLevel::Info,
            "save_queue.coalesce",
            "replaced_queued_save",
            Some(&replaced_job.request_id),
            Some(
                serde_json::json!({
                    "output_dir": &output_dir,
                    "new_request_id": &new_request_id,
                })
                .to_string(),
            ),
        );
    }
}

fn upsert_ordered<K, V>(
    order: &mut VecDeque<K>,
    pending: &mut HashMap<K, V>,
    key: K,
    value: V,
) -> Option<V>
where
    K: Eq + Hash + Clone,
{
    match pending.entry(key) {
        Entry::Occupied(mut entry) => Some(entry.insert(value)),
        Entry::Vacant(entry) => {
            order.push_back(entry.key().clone());
            entry.insert(value);
            None
        }
    }
}

fn run_save(logger: &AppRunLogger, job: SaveJob) {
    let SaveJob {
        app,
        input_path,
        output_dir,
        request_id,
        pending,
        toast_message,
    } = job;
    logger.log_rust(
        AppLogLevel::Info,
        "save_queue.save.start",
        "save_start",
        Some(&request_id),
        Some(serde_json::json!({"output_dir": &output_dir}).to_string()),
    );
    let start = std::time::Instant::now();
    match save_pending(pending) {
        Ok(timings) => {
            let duration_ms = start.elapsed().as_millis() as u64;
            let save_msg = format!("save done in {}ms", duration_ms);
            logger.log_rust(
                AppLogLevel::Info,
                "save_queue.save.done",
                &save_msg,
                Some(&request_id),
                Some(
                    serde_json::json!({
                        "output_dir": &output_dir,
                        "duration_ms": duration_ms,
                        "save_base_ms": timings.save_base_ms,
                        "save_normal_ms": timings.save_normal_ms,
                        "save_ao_ms": timings.save_ao_ms,
                        "save_roughness_ms": timings.save_roughness_ms,
                        "save_metallic_ms": timings.save_metallic_ms,
                        "save_orm_ms": timings.save_orm_ms,
                        "save_height_ms": timings.save_height_ms,
                        "save_metadata_ms": timings.save_metadata_ms,
                        "save_wall_ms": timings.save_wall_ms,
                    })
                    .to_string(),
                ),
            );
            let _ = app.emit(
                "textureportal-save",
                SavePayload {
                    request_id: request_id.clone(),
                    output_dir: output_dir.clone(),
                    timings,
                },
            );
            let _ = app.emit(
                "textureportal-status",
                StatusPayload {
                    state: StatusState::Done,
                    request_id: request_id.clone(),
                    input_path: input_path.clone(),
                    output_dir: Some(output_dir.clone()),
                    error: None,
                },
            );
            let toast_text = toast_message.unwrap_or_else(|| "Maps generated".to_string());
            ui::show_toast(&app, toast_text);
        }
        Err(err) => {
            logger.log_rust(
                AppLogLevel::Error,
                "save_queue.save.error",
                "save_failed",
                Some(&request_id),
                Some(
                    serde_json::json!({
                        "output_dir": &output_dir,
                        "error": err.to_string(),
                        "error_debug": format!("{:?}", err),
                    })
                    .to_string(),
                ),
            );
            let _ = app.emit(
                "textureportal-status",
                StatusPayload {
                    state: StatusState::Error,
                    request_id,
                    input_path,
                    output_dir: Some(output_dir.clone()),
                    error: Some(err.to_string()),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::upsert_ordered;
    use std::collections::{HashMap, VecDeque};

    #[test]
    fn upsert_ordered_replaces_by_key() {
        let mut order: VecDeque<String> = VecDeque::new();
        let mut pending: HashMap<String, i32> = HashMap::new();

        let replaced = upsert_ordered(&mut order, &mut pending, "out".to_string(), 1);
        assert!(replaced.is_none());
        assert_eq!(order.len(), 1);
        assert_eq!(pending.get("out"), Some(&1));

        let replaced = upsert_ordered(&mut order, &mut pending, "out".to_string(), 2);
        assert_eq!(replaced, Some(1));
        assert_eq!(order.len(), 1);
        assert_eq!(pending.get("out"), Some(&2));
    }
}
