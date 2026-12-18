use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use ort::environment::Environment;
use ort::ep;
use ort::session::Session;
use ort::value::TensorRef;

use crate::config::options::ComputeBackend;
use crate::core::image::RgbImage;

use super::post::{prepare_input_nchw, OUT_CHANNELS};

struct CachedSession {
    model_path: PathBuf,
    use_gpu: bool,
    res: usize,
    session: Session,
}

static ORT_ENV: OnceLock<Result<Environment, String>> = OnceLock::new();
static CACHED_SESSION: OnceLock<Mutex<Option<CachedSession>>> = OnceLock::new();

pub struct RawInferenceResult {
    pub output_nchw: Vec<f32>,
    pub res: usize,
    pub pad_px: usize,
    pub use_tta: bool,
    pub model_id: String,
    pub executed_backend: ComputeBackend,
    pub fallback_reason: Option<String>,
}

pub fn choose_infer_res(width: usize, height: usize, use_gpu: bool) -> usize {
    if let Ok(raw) = std::env::var("TEXTUREPORTAL_NEURAL_RES") {
        if let Ok(parsed) = raw.trim().parse::<usize>() {
            if parsed == 512 || parsed == 1024 {
                return parsed;
            }
        }
    }
    if use_gpu && width.max(height) >= 768 {
        1024
    } else {
        512
    }
}

pub fn choose_use_tta(use_gpu: bool) -> bool {
    if let Ok(raw) = std::env::var("TEXTUREPORTAL_NEURAL_TTA") {
        let lower = raw.trim().to_ascii_lowercase();
        if matches!(lower.as_str(), "0" | "false" | "off" | "no") {
            return false;
        }
        if matches!(lower.as_str(), "1" | "true" | "on" | "yes") {
            return true;
        }
    }
    use_gpu
}

fn get_env(ort_dylib: &Path) -> Result<Environment, String> {
    let res = ORT_ENV.get_or_init(|| {
        let env = ort::init_from(ort_dylib)
            .map_err(|e| format!("failed to load ONNX Runtime from {}: {e}", ort_dylib.display()))?
            .with_name("textureportal")
            .build()
            .map_err(|e| format!("failed to initialize ONNX Runtime environment: {e}"))?;
        Ok(env)
    });
    res.clone()
}

fn build_session(
    env: &Environment,
    model_path: &Path,
    res: usize,
    use_gpu: bool,
) -> Result<Session, String> {
    let mut builder = Session::builder(env)
        .map_err(|e| format!("failed to create ORT session builder: {e}"))?
        .with_dimension_override("height", res as i64)
        .map_err(|e| format!("failed to override height dim: {e}"))?
        .with_dimension_override("width", res as i64)
        .map_err(|e| format!("failed to override width dim: {e}"))?;

    if use_gpu {
        let dml = ep::DirectML::default()
            .with_performance_preference(ep::directml::PerformancePreference::HighPerformance)
            .build()
            .error_on_failure();
        builder = builder
            .with_memory_pattern(false)
            .map_err(|e| format!("failed to disable memory pattern for DirectML: {e}"))?
            .with_parallel_execution(false)
            .map_err(|e| format!("failed to set sequential mode for DirectML: {e}"))?
            .with_execution_providers([dml])
            .map_err(|e| format!("DirectML EP unavailable: {e}"))?;
    } else {
        builder = builder
            .with_execution_providers([ep::CPU::default().build()])
            .map_err(|e| format!("CPU EP setup failed: {e}"))?;
    }

    builder
        .commit_from_file(model_path)
        .map_err(|e| format!("failed to load ONNX model {}: {e}", model_path.display()))
}

fn run_single_pass(session: &mut Session, input_nchw: &[f32], res: usize) -> Result<Vec<f32>, String> {
    let tensor = TensorRef::from_array_view(([1usize, 3, res, res], input_nchw))
        .map_err(|e| format!("failed to build input tensor: {e}"))?;
    let outputs = session
        .run(ort::inputs!["input_rgb" => tensor])
        .map_err(|e| format!("ONNX Runtime inference failed: {e}"))?;
    let output_val = outputs
        .get("pbr_maps")
        .ok_or_else(|| "ONNX output 'pbr_maps' missing".to_string())?;
    let (shape, data) = output_val
        .try_extract_tensor::<f32>()
        .map_err(|e| format!("failed to extract output tensor: {e}"))?;
    let expected = OUT_CHANNELS * res * res;
    if data.len() != expected || shape.len() != 4 {
        return Err(format!(
            "unexpected neural output shape {:?} (len {}, expected {expected})",
            shape,
            data.len()
        ));
    }
    Ok(data.to_vec())
}

fn transform_input(src: &[f32], res: usize, hf: bool, vf: bool) -> Vec<f32> {
    if !hf && !vf {
        return src.to_vec();
    }
    let plane = res * res;
    let mut dst = vec![0.0f32; 3 * plane];
    for c in 0..3 {
        let base = c * plane;
        for y in 0..res {
            let sy = if vf { res - 1 - y } else { y };
            for x in 0..res {
                let sx = if hf { res - 1 - x } else { x };
                dst[base + y * res + x] = src[base + sy * res + sx];
            }
        }
    }
    dst
}

fn accumulate_untransformed(
    acc: &mut [f32],
    src: &[f32],
    res: usize,
    hf: bool,
    vf: bool,
    weight: f32,
) {
    let plane = res * res;
    for c in 0..OUT_CHANNELS {
        let sign = match c {
            11 if hf => -1.0f32,
            12 if vf => -1.0f32,
            _ => 1.0f32,
        };
        let base = c * plane;
        for y in 0..res {
            let sy = if vf { res - 1 - y } else { y };
            for x in 0..res {
                let sx = if hf { res - 1 - x } else { x };
                acc[base + y * res + x] += src[base + sy * res + sx] * sign * weight;
            }
        }
    }
}

fn normalize_normals(nchw: &mut [f32], res: usize) {
    let plane = res * res;
    let nx_off = 11 * plane;
    let ny_off = 12 * plane;
    let nz_off = 13 * plane;
    for i in 0..plane {
        let nx = nchw[nx_off + i];
        let ny = nchw[ny_off + i];
        let nz = nchw[nz_off + i];
        let inv = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6).recip();
        nchw[nx_off + i] = nx * inv;
        nchw[ny_off + i] = ny * inv;
        nchw[nz_off + i] = nz * inv;
    }
}

fn execute_with_session(
    session: &mut Session,
    input_nchw: &[f32],
    res: usize,
    use_tta: bool,
) -> Result<Vec<f32>, String> {
    if !use_tta {
        return run_single_pass(session, input_nchw, res);
    }
    let transforms = [(false, false), (true, false), (false, true), (true, true)];
    let weight = 1.0 / transforms.len() as f32;
    let mut acc = vec![0.0f32; OUT_CHANNELS * res * res];
    for (hf, vf) in transforms {
        let x = transform_input(input_nchw, res, hf, vf);
        let y = run_single_pass(session, &x, res)?;
        accumulate_untransformed(&mut acc, &y, res, hf, vf, weight);
    }
    normalize_normals(&mut acc, res);
    Ok(acc)
}

pub fn run_tpnet_v3_onnx(
    model_path: &Path,
    ort_dylib: &Path,
    source_linear: &RgbImage,
    seamless: bool,
    requested_backend: ComputeBackend,
) -> Result<RawInferenceResult, String> {
    let env = get_env(ort_dylib)?;
    let want_gpu = matches!(requested_backend, ComputeBackend::Auto | ComputeBackend::Gpu);
    let cache = CACHED_SESSION.get_or_init(|| Mutex::new(None));
    let mut guard = cache
        .lock()
        .map_err(|_| "neural session cache lock poisoned".to_string())?;

    let model_id = model_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("tpnet_v3_r6")
        .to_string();
    let mut fallback_reason = None;
    if want_gpu {
        let gpu_res = choose_infer_res(source_linear.width(), source_linear.height(), true);
        let gpu_tta = choose_use_tta(true);
        let (input_nchw, pad_px) = prepare_input_nchw(source_linear, gpu_res, seamless);
        let gpu_attempt: Result<Vec<f32>, String> = match guard.as_mut() {
            Some(cached) if cached.model_path == model_path && cached.use_gpu && cached.res == gpu_res => {
                execute_with_session(&mut cached.session, &input_nchw, gpu_res, gpu_tta)
            }
            _ => match build_session(&env, model_path, gpu_res, true) {
                Ok(mut session) => {
                    let res_out = execute_with_session(&mut session, &input_nchw, gpu_res, gpu_tta);
                    if res_out.is_ok() {
                        *guard = Some(CachedSession {
                            model_path: model_path.to_path_buf(),
                            use_gpu: true,
                            res: gpu_res,
                            session,
                        });
                    }
                    res_out
                }
                Err(e) => Err(e),
            },
        };
        match gpu_attempt {
            Ok(output_nchw) => {
                return Ok(RawInferenceResult {
                    output_nchw,
                    res: gpu_res,
                    pad_px,
                    use_tta: gpu_tta,
                    model_id,
                    executed_backend: ComputeBackend::Gpu,
                    fallback_reason: None,
                });
            }
            Err(err) => {
                fallback_reason = Some(format!("neural_gpu_fallback_to_cpu: {err}"));
            }
        }
    }

    let cpu_res = choose_infer_res(source_linear.width(), source_linear.height(), false);
    let cpu_tta = choose_use_tta(false);
    let (input_nchw, pad_px) = prepare_input_nchw(source_linear, cpu_res, seamless);
    let output_nchw = match guard.as_mut() {
        Some(cached) if cached.model_path == model_path && !cached.use_gpu && cached.res == cpu_res => {
            execute_with_session(&mut cached.session, &input_nchw, cpu_res, cpu_tta)?
        }
        _ => {
            let mut session = build_session(&env, model_path, cpu_res, false)?;
            let out = execute_with_session(&mut session, &input_nchw, cpu_res, cpu_tta)?;
            *guard = Some(CachedSession {
                model_path: model_path.to_path_buf(),
                use_gpu: false,
                res: cpu_res,
                session,
            });
            out
        }
    };
    Ok(RawInferenceResult {
        output_nchw,
        res: cpu_res,
        pad_px,
        use_tta: cpu_tta,
        model_id,
        executed_backend: ComputeBackend::Cpu,
        fallback_reason,
    })
}
