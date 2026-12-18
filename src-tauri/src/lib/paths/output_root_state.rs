use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct OutputRootState {
    inner: Arc<Mutex<Option<String>>>,
    last_output_io: Arc<Mutex<Option<String>>>,
}

impl OutputRootState {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(None)),
            last_output_io: Arc::new(Mutex::new(None)),
        }
    }

    pub fn get(&self) -> Option<String> {
        self.inner.lock().ok().and_then(|guard| guard.clone())
    }

    pub fn set(&self, value: Option<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            *guard = value;
        }
    }

    pub fn last_output_io(&self) -> Option<String> {
        self.last_output_io
            .lock()
            .ok()
            .and_then(|guard| guard.clone())
    }

    pub fn set_last_output_io(&self, value: String) {
        if let Ok(mut guard) = self.last_output_io.lock() {
            *guard = Some(value);
        }
    }

    pub fn effective(&self) -> Option<String> {
        if let Some(override_val) = self.get() {
            return Some(override_val);
        }
        textureportal_runtime::paths::env_with_legacy(
            "TEXTUREPORTAL_OUTPUT_DIR",
            "TEXTUREFORGE_OUTPUT_DIR",
        )
    }
}

impl Default for OutputRootState {
    fn default() -> Self {
        Self::new()
    }
}
