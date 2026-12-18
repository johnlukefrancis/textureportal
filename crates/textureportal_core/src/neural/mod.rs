pub mod post;
#[cfg(not(target_arch = "wasm32"))]
pub mod runtime;
pub mod weights;

use crate::config::options::{ComputeBackend, DeriveEngine, SurfaceIntent};
use crate::core::image::RgbImage;
use crate::filters::backend_report::BackendUsage;
use crate::io::error::{Result, TexturePortalError};

pub use post::NeuralPbrOutputs;
pub use weights::{neural_runtime_status, NeuralRuntimeStatus, MODEL_DISPLAY_NAME};

pub const NEURAL_ALGORITHM_VERSION: &str = "tpnet_v3_r6";

pub enum NeuralAttempt {
    Used {
        outputs: NeuralPbrOutputs,
        provenance: Vec<String>,
        warnings: Vec<String>,
    },
    Skipped {
        warning: Option<String>,
    },
}

pub fn is_neural_eligible(source_linear: &RgbImage) -> bool {
    if source_linear.width() < 32 || source_linear.height() < 32 {
        return false;
    }
    let data = source_linear.data();
    let num_pixels = data.len() / 3;
    let step = (num_pixels / 4096).max(1);
    let mut sum = 0.0f64;
    let mut sum2 = 0.0f64;
    let mut count = 0u64;
    for px in data.chunks_exact(3).step_by(step) {
        let l = (0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2]) as f64;
        sum += l;
        sum2 += l * l;
        count += 1;
    }
    if count == 0 {
        return false;
    }
    let mean = sum / count as f64;
    let var = (sum2 / count as f64 - mean * mean).max(0.0);
    var.sqrt() > 0.008
}

#[cfg(not(target_arch = "wasm32"))]
pub fn try_derive_neural(
    source_linear: &RgbImage,
    intent: &SurfaceIntent,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
) -> Result<NeuralAttempt> {
    if intent.engine == DeriveEngine::Algorithmic {
        return Ok(NeuralAttempt::Skipped { warning: None });
    }
    if !is_neural_eligible(source_linear) {
        if intent.engine == DeriveEngine::Neural {
            return Err(TexturePortalError::InvalidInput(
                "neural engine requires a non-uniform texture at least 32x32 pixels".to_string(),
            ));
        }
        return Ok(NeuralAttempt::Skipped { warning: None });
    }

    let model_path = weights::discover_model_path();
    let ort_path = weights::discover_ort_dylib_path(model_path.as_deref());
    let (Some(model_path), Some(ort_path)) = (model_path, ort_path) else {
        let status = neural_runtime_status();
        if intent.engine == DeriveEngine::Neural {
            return Err(TexturePortalError::InvalidInput(format!(
                "neural engine unavailable: {}",
                status.detail
            )));
        }
        return Ok(NeuralAttempt::Skipped { warning: None });
    };

    let seamless = post::is_likely_seamless(source_linear);
    match runtime::run_tpnet_v3_onnx(&model_path, &ort_path, source_linear, seamless, backend) {
        Ok(raw) => {
            backend_usage.record("neural.tpnet_v3_r6", raw.executed_backend);
            let mut warnings = Vec::new();
            if let Some(reason) = raw.fallback_reason {
                warnings.push(reason);
            }
            let provenance = vec![
                format!("neural_model:{}", raw.model_id),
                format!(
                    "neural_infer:{}_{}",
                    raw.res,
                    if raw.use_tta { "tta4" } else { "1x" }
                ),
            ];
            let outputs = post::decode_and_fuse_v3(
                &raw.output_nchw,
                raw.res,
                raw.pad_px,
                source_linear,
                intent,
                seamless,
            );
            Ok(NeuralAttempt::Used {
                outputs,
                provenance,
                warnings,
            })
        }
        Err(err) => {
            if intent.engine == DeriveEngine::Neural {
                Err(TexturePortalError::InvalidInput(format!(
                    "neural inference failed: {err}"
                )))
            } else {
                Ok(NeuralAttempt::Skipped {
                    warning: Some(format!("neural_fallback_to_v1_5: {err}")),
                })
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub fn try_derive_neural(
    _source_linear: &RgbImage,
    intent: &SurfaceIntent,
    _backend: ComputeBackend,
    _backend_usage: &mut BackendUsage,
) -> Result<NeuralAttempt> {
    if intent.engine == DeriveEngine::Neural {
        return Err(TexturePortalError::InvalidInput(
            "TPNetV3 neural engine is desktop/CLI only; browser uses v1.5 algorithmic".to_string(),
        ));
    }
    Ok(NeuralAttempt::Skipped { warning: None })
}
