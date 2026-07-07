// Path: crates/textureportal_core/src/pipeline/session.rs
// Description: Pipeline session wrapper for reuse.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use crate::config::options::SurfaceIntent;
use crate::io::error::Result;
use crate::io::fs::{load_rgb_linear_with_source, LoadedRgbImage};
use crate::pipeline::api::{
    derive_pbr_maps_deferred_from_loaded_with_naming, DeriveOutput, OutputNaming,
};
use crate::pipeline::save::PendingSave;

pub struct PipelineSession {
    cache: Option<InputCache>,
}

impl Default for PipelineSession {
    fn default() -> Self {
        Self::new()
    }
}

pub struct SessionOutput {
    pub output: DeriveOutput,
    pub pending_save: Option<PendingSave>,
}

struct InputCache {
    path: PathBuf,
    modified: Option<SystemTime>,
    len: u64,
    loaded: Arc<LoadedRgbImage>,
}

impl PipelineSession {
    pub fn new() -> Self {
        Self { cache: None }
    }

    pub fn derive_pbr_maps(
        &mut self,
        input_path: impl AsRef<Path>,
        output_dir: impl AsRef<Path>,
        intent: SurfaceIntent,
    ) -> Result<SessionOutput> {
        let naming = OutputNaming::default();
        self.derive_pbr_maps_with_naming(input_path, output_dir, intent, naming)
    }

    pub fn derive_pbr_maps_with_naming(
        &mut self,
        input_path: impl AsRef<Path>,
        output_dir: impl AsRef<Path>,
        intent: SurfaceIntent,
        naming: OutputNaming,
    ) -> Result<SessionOutput> {
        let input_path = input_path.as_ref();
        let output_dir = output_dir.as_ref();

        let load_start = Instant::now();
        let (loaded, cache_hit) = self.load_cached(input_path)?;
        let load_ms = if cache_hit {
            0
        } else {
            load_start.elapsed().as_millis() as u64
        };

        let intent = intent.sanitized();
        let (output, pending_save) = derive_pbr_maps_deferred_from_loaded_with_naming(
            loaded.as_ref(),
            input_path,
            output_dir,
            intent,
            load_ms,
            &naming,
        )?;

        Ok(SessionOutput {
            output,
            pending_save: Some(pending_save),
        })
    }

    fn load_cached(&mut self, path: &Path) -> Result<(Arc<LoadedRgbImage>, bool)> {
        let metadata = std::fs::metadata(path)?;
        let modified = metadata.modified().ok();
        let len = metadata.len();
        let cache_valid = self.cache.as_ref().is_some_and(|cache| {
            cache.path == path && cache.modified == modified && cache.len == len
        });

        if !cache_valid {
            let loaded = load_rgb_linear_with_source(path)?;
            self.cache = Some(InputCache {
                path: path.to_path_buf(),
                modified,
                len,
                loaded: Arc::new(loaded),
            });
        }

        let loaded = self.cache.as_ref().expect("cache set");
        Ok((Arc::clone(&loaded.loaded), cache_valid))
    }
}
