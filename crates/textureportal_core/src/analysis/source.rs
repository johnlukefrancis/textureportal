use crate::analysis::lighting::{broad_lighting_artifact_mask, no_broad_lighting_mask};
use crate::config::effective_intent::{
    BackendExecution, EffectiveSourceMode, EffectiveStructurePolarity, EffectiveSurfaceIntent,
    MaterialProfileValues, StructurePolarityCandidate,
};
use crate::config::options::{
    ComputeBackend, MaterialSemantics, SourceMode, StructurePolarity, SurfaceIntent,
};
use crate::config::profiles::{profile_values, PROFILE_CATALOG_VERSION};
use crate::core::image::{FloatImage, RgbImage};
#[cfg(target_arch = "wasm32")]
use crate::derive::structure::chroma_edge_mask_with_backend_async;
use crate::derive::structure::{chroma_edge_mask_with_backend, luminance};
use crate::filters::backend_report::BackendUsage;
use crate::filters::scale_space::WrappedScaleSpace;

pub const ALGORITHM_VERSION: &str = "material_profiled_pbr_v1_5";
pub const PROFILE_VERSION: &str = PROFILE_CATALOG_VERSION;

#[derive(Clone, Debug)]
pub struct SourceAnalysis {
    pub base_color: RgbImage,
    pub luminance: FloatImage,
    pub chroma_edge_mask: FloatImage,
    pub illumination: FloatImage,
    pub broad_lighting_mask: FloatImage,
    pub low_frequency_range: f32,
    pub chroma_edge_mean: f32,
    pub highlight_pct: f32,
    pub source_confidence: f32,
    pub assumptions: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn analyze_source(
    base: &RgbImage,
    intent: &SurfaceIntent,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
) -> (SourceAnalysis, EffectiveSourceMode) {
    let lum = luminance(base);
    let min_dim = base.width().min(base.height()) as f32;
    let sigma = (min_dim * 0.22).max(1.0);
    let mid_sigma = (min_dim * 0.055).max(1.0);
    let mut scale_space = WrappedScaleSpace::new(&lum, backend, backend_usage);
    let illumination = scale_space.blur(sigma, "source.illumination_blur");
    let mid_illumination = scale_space.blur(mid_sigma, "source.mid_illumination_blur");
    let chroma_edge_mask = chroma_edge_mask_with_backend(base, backend, backend_usage);
    finish_source_analysis(base, intent, lum, illumination, mid_illumination, chroma_edge_mask)
}

pub fn analyze_source_for_neural(
    base: &RgbImage,
    intent: &SurfaceIntent,
) -> (SourceAnalysis, EffectiveSourceMode) {
    let lum = luminance(base);
    let highlight_pct = pct_where(&lum, 0.92);
    let (low_frequency_range, chroma_edge_mean) = coarse_source_metrics(base, &lum);
    let (source_mode, assumption) = match intent.source_mode {
        SourceMode::Albedo => (EffectiveSourceMode::Albedo, "declared_source_albedo"),
        SourceMode::LitCapture => (EffectiveSourceMode::LitCapture, "declared_source_lit_capture"),
        SourceMode::Auto => (EffectiveSourceMode::LitCapture, "neural_auto_delight"),
    };
    let mut warnings = Vec::new();
    let mut confidence = match source_mode {
        EffectiveSourceMode::Albedo => 0.92 - (low_frequency_range * 0.5).min(0.35),
        EffectiveSourceMode::LitCapture => 0.88 - (chroma_edge_mean * 0.45).min(0.3),
    };
    if highlight_pct > 1.0 {
        confidence -= 0.12;
        warnings.push("highlight_pixels_make_lit_capture_separation_less_certain".to_string());
    }
    confidence = confidence.clamp(0.05, 1.0);
    if confidence < 0.65 {
        warnings.push("source_interpretation_low_confidence".to_string());
    }
    let empty_f = FloatImage::new(1, 1, 0.0);
    let empty_rgb = RgbImage::new(1, 1, [0.0, 0.0, 0.0]);
    (
        SourceAnalysis {
            base_color: empty_rgb,
            luminance: lum,
            chroma_edge_mask: empty_f.clone(),
            illumination: empty_f.clone(),
            broad_lighting_mask: empty_f,
            low_frequency_range,
            chroma_edge_mean,
            highlight_pct,
            source_confidence: confidence,
            assumptions: vec![assumption.to_string()],
            warnings,
        },
        source_mode,
    )
}

fn coarse_source_metrics(base: &RgbImage, lum: &FloatImage) -> (f32, f32) {
    let sw = base.width();
    let sh = base.height();
    let gw = sw.min(64).max(1);
    let gh = sh.min(64).max(1);
    let mut grid_l = vec![0.0f32; gw * gh];
    let mut grid_rg = vec![[0.0f32; 2]; gw * gh];
    for gy in 0..gh {
        let y0 = gy * sh / gh;
        let y1 = ((gy + 1) * sh / gh).max(y0 + 1).min(sh);
        for gx in 0..gw {
            let x0 = gx * sw / gw;
            let x1 = ((gx + 1) * sw / gw).max(x0 + 1).min(sw);
            let mut l_acc = 0.0f32;
            let mut r_acc = 0.0f32;
            let mut g_acc = 0.0f32;
            let mut b_acc = 0.0f32;
            let mut cnt = 0.0f32;
            for y in y0..y1 {
                for x in x0..x1 {
                    let px = base.get(x, y);
                    l_acc += lum.get(x, y);
                    r_acc += px[0];
                    g_acc += px[1];
                    b_acc += px[2];
                    cnt += 1.0;
                }
            }
            let inv = 1.0 / cnt.max(1.0);
            let r = r_acc * inv;
            let g = g_acc * inv;
            let b = b_acc * inv;
            let sum = (r + g + b).max(1e-4);
            grid_l[gy * gw + gx] = l_acc * inv;
            grid_rg[gy * gw + gx] = [r / sum, g / sum];
        }
    }
    let radius = (gw.min(gh) / 5).max(1) as isize;
    let mut min_i = f32::INFINITY;
    let mut max_i = f32::NEG_INFINITY;
    let mut chroma_sum = 0.0f32;
    for y in 0..gh {
        let yn = (y + 1) % gh;
        for x in 0..gw {
            let xn = (x + 1) % gw;
            let mut acc = 0.0f32;
            let mut cnt = 0.0f32;
            for dy in -radius..=radius {
                let yy = (y as isize + dy).rem_euclid(gh as isize) as usize;
                for dx in -radius..=radius {
                    let xx = (x as isize + dx).rem_euclid(gw as isize) as usize;
                    acc += grid_l[yy * gw + xx];
                    cnt += 1.0;
                }
            }
            let blurred = acc / cnt.max(1.0);
            min_i = min_i.min(blurred);
            max_i = max_i.max(blurred);
            let c0 = grid_rg[y * gw + x];
            let cx = grid_rg[y * gw + xn];
            let cy = grid_rg[yn * gw + x];
            let dx = (cx[0] - c0[0]).abs() + (cx[1] - c0[1]).abs();
            let dy = (cy[0] - c0[0]).abs() + (cy[1] - c0[1]).abs();
            chroma_sum += (dx + dy).min(1.0);
        }
    }
    let low_freq_range = (max_i - min_i).max(0.0);
    let chroma_edge_mean = (chroma_sum / (gw * gh).max(1) as f32).clamp(0.0, 1.0);
    (low_freq_range, chroma_edge_mean)
}

#[cfg(target_arch = "wasm32")]
pub async fn analyze_source_async(
    base: &RgbImage,
    intent: &SurfaceIntent,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
) -> (SourceAnalysis, EffectiveSourceMode) {
    let lum = luminance(base);
    let min_dim = base.width().min(base.height()) as f32;
    let sigma = (min_dim * 0.22).max(1.0);
    let mid_sigma = (min_dim * 0.055).max(1.0);
    let mut scale_space = WrappedScaleSpace::new(&lum, backend, backend_usage);
    let illumination = scale_space
        .blur_async(sigma, "source.illumination_blur")
        .await;
    let mid_illumination = scale_space
        .blur_async(mid_sigma, "source.mid_illumination_blur")
        .await;
    let chroma_edge_mask = chroma_edge_mask_with_backend_async(base, backend, backend_usage).await;
    finish_source_analysis(base, intent, lum, illumination, mid_illumination, chroma_edge_mask)
}

fn finish_source_analysis(
    base: &RgbImage,
    intent: &SurfaceIntent,
    lum: FloatImage,
    illumination: FloatImage,
    mid_illumination: FloatImage,
    chroma_edge_mask: FloatImage,
) -> (SourceAnalysis, EffectiveSourceMode) {
    let (min_i, max_i) = min_max(&illumination);
    let low_frequency_range = (max_i - min_i).max(0.0);
    let chroma_edge_mean = mean(&chroma_edge_mask);
    let highlight_pct = pct_where(&lum, 0.92);

    let mut warnings = Vec::new();
    let mut assumptions = Vec::new();
    let source_mode = match intent.source_mode {
        SourceMode::Albedo => {
            assumptions.push("declared_source_albedo".to_string());
            EffectiveSourceMode::Albedo
        }
        SourceMode::LitCapture => {
            assumptions.push("declared_source_lit_capture".to_string());
            EffectiveSourceMode::LitCapture
        }
        SourceMode::Auto => {
            let lit_score = low_frequency_range - chroma_edge_mean * 0.25;
            if lit_score > 0.12 {
                assumptions.push("auto_source_lit_capture_from_low_frequency_range".to_string());
                EffectiveSourceMode::LitCapture
            } else {
                assumptions.push("auto_source_albedo_from_low_frequency_range".to_string());
                EffectiveSourceMode::Albedo
            }
        }
    };

    let mut confidence = match source_mode {
        EffectiveSourceMode::Albedo => 0.92 - (low_frequency_range * 0.5).min(0.35),
        EffectiveSourceMode::LitCapture => 0.82 - (chroma_edge_mean * 0.55).min(0.3),
    };
    if highlight_pct > 1.0 {
        confidence -= 0.12;
        warnings.push("highlight_pixels_make_lit_capture_separation_less_certain".to_string());
    }
    if intent.source_mode == SourceMode::Auto {
        confidence -= 0.08;
    }
    confidence = confidence.clamp(0.05, 1.0);
    if confidence < 0.65 {
        warnings.push("source_interpretation_low_confidence".to_string());
    }

    let base_color = match source_mode {
        EffectiveSourceMode::Albedo => base.clone(),
        EffectiveSourceMode::LitCapture => {
            apply_illumination_separation(base, &illumination, &mid_illumination, &chroma_edge_mask)
        }
    };
    let broad_lighting_mask = match source_mode {
        EffectiveSourceMode::Albedo => no_broad_lighting_mask(base.width(), base.height()),
        EffectiveSourceMode::LitCapture => broad_lighting_artifact_mask(&lum, &illumination),
    };

    (
        SourceAnalysis {
            base_color,
            luminance: lum,
            chroma_edge_mask,
            illumination,
            broad_lighting_mask,
            low_frequency_range,
            chroma_edge_mean,
            highlight_pct,
            source_confidence: confidence,
            assumptions,
            warnings,
        },
        source_mode,
    )
}

pub fn resolve_effective_intent(
    intent: &SurfaceIntent,
    analysis: &SourceAnalysis,
    source_mode: EffectiveSourceMode,
    gpu_fallback: bool,
) -> EffectiveSurfaceIntent {
    let profile = profile_values(intent.material_profile);
    let (polarity, polarity_confidence, polarity_candidates) =
        evaluate_polarity(intent.structure_polarity, analysis);
    let mut warnings = analysis.warnings.clone();
    if intent.structure_polarity == StructurePolarity::Auto {
        warnings.push("structure_polarity_auto_requires_candidate_confirmation".to_string());
    }
    if polarity_confidence < 0.65 {
        warnings.push("structure_polarity_low_confidence".to_string());
    }
    if profile.fidelity_requires_confirmation {
        warnings.push("material_profile_requires_intent_confirmation".to_string());
    }
    if intent.material_semantics == MaterialSemantics::Mixed && intent.metallic_mask.is_none() {
        warnings.push("mixed_material_requires_explicit_metallic_mask".to_string());
    }
    if gpu_fallback {
        warnings.push("gpu_requested_reference_cpu_fallback".to_string());
    }

    EffectiveSurfaceIntent {
        algorithm_version: ALGORITHM_VERSION.to_string(),
        profile_version: PROFILE_VERSION.to_string(),
        source_mode,
        source_confidence: analysis.source_confidence,
        source_assumptions: analysis.assumptions.clone(),
        material_profile: MaterialProfileValues {
            id: intent.material_profile,
            tile_span_m: intent.tile_span_m,
            relief_amplitude_m: intent.relief_amplitude_m,
            ao_distance_m: intent.ao_distance_m,
            roughness_prior: intent.roughness_prior,
            default_semantics: profile.default_semantics,
        },
        profile_default_overrides: profile_default_overrides(intent),
        material_semantics: intent.material_semantics,
        structure_polarity: polarity,
        polarity_confidence,
        polarity_candidates,
        metallic_mask: intent.metallic_mask.clone(),
        compute_backend: BackendExecution::Cpu,
        requested_compute_backend: intent.compute_backend,
        executed_compute_backend: BackendExecution::Cpu,
        gpu_accelerated_ops: Vec::new(),
        cpu_fallback_ops: Vec::new(),
        gpu_fallback,
        warnings,
    }
}

fn profile_default_overrides(intent: &SurfaceIntent) -> Vec<String> {
    let profile = profile_values(intent.material_profile);
    let mut overrides = Vec::new();
    if (intent.tile_span_m.x_m - profile.tile_span_m.x_m).abs() > 1e-6
        || (intent.tile_span_m.y_m - profile.tile_span_m.y_m).abs() > 1e-6
    {
        overrides.push("tile_span_m".to_string());
    }
    if (intent.relief_amplitude_m - profile.relief_amplitude_m).abs() > 1e-6 {
        overrides.push("relief_amplitude_m".to_string());
    }
    if intent.structure_polarity != profile.structure_polarity {
        overrides.push("structure_polarity".to_string());
    }
    if (intent.ao_distance_m - profile.ao_distance_m).abs() > 1e-6 {
        overrides.push("ao_distance_m".to_string());
    }
    if (intent.roughness_prior.baseline - profile.roughness_prior.baseline).abs() > 1e-6
        || (intent.roughness_prior.variation - profile.roughness_prior.variation).abs() > 1e-6
    {
        overrides.push("roughness_prior".to_string());
    }
    if intent.material_semantics != profile.default_semantics {
        overrides.push("material_semantics".to_string());
    }
    overrides
}

fn evaluate_polarity(
    requested: StructurePolarity,
    analysis: &SourceAnalysis,
) -> (
    EffectiveStructurePolarity,
    f32,
    Vec<StructurePolarityCandidate>,
) {
    match requested {
        StructurePolarity::LightIsHigh => {
            let polarity = EffectiveStructurePolarity::LightIsHigh;
            (
                polarity,
                1.0,
                vec![StructurePolarityCandidate {
                    polarity,
                    score: 1.0,
                    reason: "explicit_user_intent".to_string(),
                }],
            )
        }
        StructurePolarity::DarkIsHigh => {
            let polarity = EffectiveStructurePolarity::DarkIsHigh;
            (
                polarity,
                1.0,
                vec![StructurePolarityCandidate {
                    polarity,
                    score: 1.0,
                    reason: "explicit_user_intent".to_string(),
                }],
            )
        }
        StructurePolarity::Auto => {
            let ambiguity = (analysis.low_frequency_range - analysis.chroma_edge_mean)
                .abs()
                .min(0.2);
            let confidence = (0.5 + ambiguity * 0.25).clamp(0.5, 0.58);
            (
                EffectiveStructurePolarity::LightIsHigh,
                confidence,
                vec![
                    StructurePolarityCandidate {
                        polarity: EffectiveStructurePolarity::LightIsHigh,
                        score: confidence,
                        reason: "rgb_source_has_no_independent_height_polarity_reference"
                            .to_string(),
                    },
                    StructurePolarityCandidate {
                        polarity: EffectiveStructurePolarity::DarkIsHigh,
                        score: confidence,
                        reason: "rgb_source_has_no_independent_height_polarity_reference"
                            .to_string(),
                    },
                ],
            )
        }
    }
}

fn apply_illumination_separation(
    base: &RgbImage,
    illumination: &FloatImage,
    mid_illumination: &FloatImage,
    chroma_edge_mask: &FloatImage,
) -> RgbImage {
    let mean_illum = mean(illumination).max(1e-4);
    RgbImage::from_par_fn(base.width(), base.height(), |x, y| {
        let rgb = base.get(x, y);
        let broad = illumination.get(x, y).max(1e-4);
        let mid = mid_illumination.get(x, y).max(1e-4);
        let chroma_guard = (1.0 - chroma_edge_mask.get(x, y) * 0.75).clamp(0.25, 1.0);
        let broad_scale = (mean_illum / broad).clamp(0.55, 1.9);
        let mid_ratio = (broad / mid).clamp(0.72, 1.45);
        let mid_scale = 1.0 + (mid_ratio - 1.0) * 0.45 * chroma_guard;
        let scale = (broad_scale * mid_scale).clamp(0.5, 2.2);
        [
            (rgb[0] * scale).clamp(0.0, 1.0),
            (rgb[1] * scale).clamp(0.0, 1.0),
            (rgb[2] * scale).clamp(0.0, 1.0),
        ]
    })
}

fn min_max(image: &FloatImage) -> (f32, f32) {
    image.data().iter().fold(
        (f32::INFINITY, f32::NEG_INFINITY),
        |(min_v, max_v), value| (min_v.min(*value), max_v.max(*value)),
    )
}

fn mean(image: &FloatImage) -> f32 {
    image.data().iter().sum::<f32>() / image.data().len().max(1) as f32
}

fn pct_where(image: &FloatImage, threshold: f32) -> f32 {
    let count = image
        .data()
        .iter()
        .filter(|value| **value >= threshold)
        .count();
    count as f32 * 100.0 / image.data().len().max(1) as f32
}
