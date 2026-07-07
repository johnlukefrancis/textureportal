// Path: src-tauri/src/lib/registries/preview.rs
// Description: Preview asset registry for output paths.

use std::collections::{HashMap, VecDeque};

use textureportal_runtime::paths::mapping::OutputPathsIo;

const DEFAULT_CAPACITY: usize = 8;

pub struct PreviewAssetRegistry {
    capacity: usize,
    order: VecDeque<String>,
    entries: HashMap<String, OutputPathsIo>,
}

impl PreviewAssetRegistry {
    pub fn new(capacity: Option<usize>) -> Self {
        let capacity = capacity.unwrap_or(DEFAULT_CAPACITY).max(1);
        Self {
            capacity,
            order: VecDeque::with_capacity(capacity),
            entries: HashMap::new(),
        }
    }

    pub fn insert(&mut self, request_id: String, paths: OutputPathsIo) {
        if self.entries.contains_key(&request_id) {
            self.order.retain(|id| id != &request_id);
        }
        self.entries.insert(request_id.clone(), paths);
        self.order.push_back(request_id);
        while self.order.len() > self.capacity {
            if let Some(evicted) = self.order.pop_front() {
                self.entries.remove(&evicted);
            }
        }
    }

    pub fn get(&self, request_id: &str) -> Option<&OutputPathsIo> {
        self.entries.get(request_id)
    }
}
