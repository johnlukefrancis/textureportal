// Path: crates/textureportal_core/src/filters/scale_space.rs
// Description: Reusable wrapped physical scale-space filters.

use std::collections::BTreeMap;

use crate::config::options::ComputeBackend;
use crate::core::image::FloatImage;
use crate::filters::backend_report::BackendUsage;
use crate::filters::physical_blur::scale_blur;
use crate::filters::wrap_index;

const MULTIRES_TARGET_SIGMA_PX: f32 = 16.0;
const MULTIRES_MIN_DIM: usize = 32;

pub struct WrappedScaleSpace<'a> {
    input: &'a FloatImage,
    backend: ComputeBackend,
    usage: &'a mut BackendUsage,
    cache: BTreeMap<u32, CachedBlur>,
}

struct CachedBlur {
    output: FloatImage,
    executed: ComputeBackend,
}

impl<'a> WrappedScaleSpace<'a> {
    pub fn new(
        input: &'a FloatImage,
        backend: ComputeBackend,
        usage: &'a mut BackendUsage,
    ) -> Self {
        Self {
            input,
            backend,
            usage,
            cache: BTreeMap::new(),
        }
    }

    pub fn blur(&mut self, sigma_px: f32, op: &str) -> FloatImage {
        let sigma_px = sigma_px.max(0.25);
        let key = blur_key(sigma_px);
        if let Some(cached) = self.cache.get(&key) {
            self.usage.record(op, cached.executed);
            return cached.output.clone();
        }

        let (output, executed) = if let Some(scale) =
            multires_scale(sigma_px, self.input.width().min(self.input.height()))
        {
            if self.backend != ComputeBackend::Cpu {
                if let Some(output) =
                    crate::gpu::multires_blur_wrap_gpu(self.input, sigma_px, scale)
                {
                    self.usage.record(op, ComputeBackend::Gpu);
                    (output, ComputeBackend::Gpu)
                } else {
                    self.usage.record(op, ComputeBackend::Cpu);
                    (
                        multires_blur(self.input, sigma_px, scale),
                        ComputeBackend::Cpu,
                    )
                }
            } else {
                self.usage.record(op, ComputeBackend::Cpu);
                (
                    multires_blur(self.input, sigma_px, scale),
                    ComputeBackend::Cpu,
                )
            }
        } else {
            let result = scale_blur(self.input, sigma_px, self.backend, op, self.usage);
            (result, self.backend_for_direct(op))
        };
        self.cache.insert(
            key,
            CachedBlur {
                output: output.clone(),
                executed,
            },
        );
        output
    }

    #[cfg(target_arch = "wasm32")]
    pub async fn blur_async(&mut self, sigma_px: f32, op: &str) -> FloatImage {
        let sigma_px = sigma_px.max(0.25);
        let key = blur_key(sigma_px);
        if let Some(cached) = self.cache.get(&key) {
            self.usage.record(op, cached.executed);
            return cached.output.clone();
        }

        let (output, executed) = if let Some(scale) =
            multires_scale(sigma_px, self.input.width().min(self.input.height()))
        {
            if self.backend != ComputeBackend::Cpu {
                if let Some(output) =
                    crate::gpu::multires_blur_wrap_gpu_async(self.input, sigma_px, scale).await
                {
                    self.usage.record(op, ComputeBackend::Gpu);
                    (output, ComputeBackend::Gpu)
                } else {
                    self.usage.record(op, ComputeBackend::Cpu);
                    (
                        multires_blur(self.input, sigma_px, scale),
                        ComputeBackend::Cpu,
                    )
                }
            } else {
                self.usage.record(op, ComputeBackend::Cpu);
                (
                    multires_blur(self.input, sigma_px, scale),
                    ComputeBackend::Cpu,
                )
            }
        } else {
            let result = crate::filters::physical_blur::scale_blur_async(
                self.input,
                sigma_px,
                self.backend,
                op,
                self.usage,
            )
            .await;
            (result, self.backend_for_direct(op))
        };
        self.cache.insert(
            key,
            CachedBlur {
                output: output.clone(),
                executed,
            },
        );
        output
    }

    fn backend_for_direct(&self, op: &str) -> ComputeBackend {
        if self
            .usage
            .gpu_accelerated_ops()
            .iter()
            .any(|existing| existing == op)
        {
            ComputeBackend::Gpu
        } else {
            ComputeBackend::Cpu
        }
    }
}

fn blur_key(sigma_px: f32) -> u32 {
    (sigma_px * 1024.0).round().clamp(1.0, u32::MAX as f32) as u32
}

fn multires_scale(sigma_px: f32, min_dim: usize) -> Option<usize> {
    let mut scale = 1usize;
    while sigma_px / scale as f32 > MULTIRES_TARGET_SIGMA_PX
        && min_dim / (scale * 2) >= MULTIRES_MIN_DIM
    {
        scale *= 2;
    }
    (scale > 1).then_some(scale)
}

fn multires_blur(input: &FloatImage, sigma_px: f32, scale: usize) -> FloatImage {
    let low = downsample_average_wrap(input, scale);
    let mut usage = BackendUsage::new(ComputeBackend::Cpu);
    let blurred = scale_blur(
        &low,
        (sigma_px / scale as f32).max(0.25),
        ComputeBackend::Cpu,
        "scale_space.low_blur",
        &mut usage,
    );
    upsample_bilinear_wrap(&blurred, input.width(), input.height())
}

fn downsample_average_wrap(input: &FloatImage, scale: usize) -> FloatImage {
    let width = input.width().div_ceil(scale).max(1);
    let height = input.height().div_ceil(scale).max(1);
    FloatImage::from_par_fn(width, height, |x, y| {
        let mut sum = 0.0;
        for yy in 0..scale {
            for xx in 0..scale {
                let sx = (x * scale + xx) % input.width();
                let sy = (y * scale + yy) % input.height();
                sum += input.get(sx, sy);
            }
        }
        sum / (scale * scale) as f32
    })
}

fn upsample_bilinear_wrap(input: &FloatImage, width: usize, height: usize) -> FloatImage {
    FloatImage::from_par_fn(width, height, |x, y| {
        let src_x = (x as f32 + 0.5) * input.width() as f32 / width.max(1) as f32 - 0.5;
        let src_y = (y as f32 + 0.5) * input.height() as f32 / height.max(1) as f32 - 0.5;
        let x0 = src_x.floor() as isize;
        let y0 = src_y.floor() as isize;
        let x1 = x0 + 1;
        let y1 = y0 + 1;
        let tx = src_x - x0 as f32;
        let ty = src_y - y0 as f32;
        let top = lerp(
            input.get(
                wrap_index(x0, input.width()),
                wrap_index(y0, input.height()),
            ),
            input.get(
                wrap_index(x1, input.width()),
                wrap_index(y0, input.height()),
            ),
            tx,
        );
        let bottom = lerp(
            input.get(
                wrap_index(x0, input.width()),
                wrap_index(y1, input.height()),
            ),
            input.get(
                wrap_index(x1, input.width()),
                wrap_index(y1, input.height()),
            ),
            tx,
        );
        lerp(top, bottom, ty)
    })
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_multires_blur_matches_cpu_reference_when_available() {
        let input = FloatImage::from_fn(128, 128, |x, y| {
            let xf = x as f32;
            let yf = y as f32;
            ((xf * 0.071).sin() * 0.35)
                + ((yf * 0.047).cos() * 0.25)
                + (((x * 13 + y * 17) % 29) as f32 / 29.0 * 0.1)
        });
        let sigma_px = 48.0;
        let scale = 4;
        let Some(gpu) = crate::gpu::multires_blur_wrap_gpu(&input, sigma_px, scale) else {
            return;
        };
        let cpu = multires_blur(&input, sigma_px, scale);
        let mut max_abs = 0.0f32;
        let mut sum_abs = 0.0f32;
        for (actual, expected) in gpu.data().iter().zip(cpu.data()) {
            let delta = (actual - expected).abs();
            max_abs = max_abs.max(delta);
            sum_abs += delta;
        }
        let mean_abs = sum_abs / gpu.data().len() as f32;
        assert!(
            max_abs < 0.0005,
            "max abs delta {max_abs} exceeded tolerance"
        );
        assert!(
            mean_abs < 0.00005,
            "mean abs delta {mean_abs} exceeded tolerance"
        );
    }
}
