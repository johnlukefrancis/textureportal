use crate::config::detail_fidelity::DetailFidelityRecord;
use crate::config::effective_intent::EffectiveStructurePolarity;
use crate::config::options::{ComputeBackend, PhysicalTileSpan};
use crate::config::source_suitability::SourceSuitabilityReport;
use crate::core::image::{FloatImage, RgbImage};
use crate::derive::structure_bands::build_physical_structure_model;
use crate::filters::backend_report::BackendUsage;
use crate::filters::physical_blur::scale_blur;
use crate::filters::scharr_backend::scharr_gradients_reported;

#[derive(Clone, Debug)]
pub struct StructureModel {
    pub relative_height: FloatImage,
    pub normal_height_m: FloatImage,
    pub normal_slope_x: FloatImage,
    pub normal_slope_y: FloatImage,
    pub ao_height_m: FloatImage,
    pub microsurface: FloatImage,
    pub detail_fidelity: DetailFidelityRecord,
    pub pixel_spacing_x_m: f32,
    pub pixel_spacing_y_m: f32,
    pub relief_amplitude_m: f32,
}

pub fn build_structure_model(
    base_color: &RgbImage,
    luminance_hint: Option<&FloatImage>,
    chroma_mask_hint: Option<&FloatImage>,
    lighting_mask_hint: Option<&FloatImage>,
    tile_span: PhysicalTileSpan,
    relief_amplitude_m: f32,
    polarity: EffectiveStructurePolarity,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
    suitability: &SourceSuitabilityReport,
    lit_capture: bool,
) -> StructureModel {
    let owned_lum;
    let lum = match luminance_hint {
        Some(lum) => lum,
        None => {
            owned_lum = luminance(base_color);
            &owned_lum
        }
    };
    let owned_chroma_mask;
    let chroma_mask = match chroma_mask_hint {
        Some(mask) => mask,
        None => {
            owned_chroma_mask = chroma_edge_mask_with_backend(base_color, backend, backend_usage);
            &owned_chroma_mask
        }
    };
    let width = base_color.width();
    let height = base_color.height();
    let owned_lighting_mask;
    let lighting_mask = match lighting_mask_hint {
        Some(mask) => mask,
        None => {
            owned_lighting_mask = FloatImage::new(width, height, 0.0);
            &owned_lighting_mask
        }
    };
    let pixel_spacing_x_m = tile_span.x_m / width.max(1) as f32;
    let pixel_spacing_y_m = tile_span.y_m / height.max(1) as f32;
    let physical = build_physical_structure_model(
        lum,
        chroma_mask,
        lighting_mask,
        tile_span,
        relief_amplitude_m,
        polarity,
        backend,
        backend_usage,
        suitability,
        lit_capture,
    );

    StructureModel {
        relative_height: physical.relative_height,
        normal_height_m: physical.normal_height_m,
        normal_slope_x: physical.normal_slope_x,
        normal_slope_y: physical.normal_slope_y,
        ao_height_m: physical.ao_height_m,
        microsurface: physical.microsurface,
        detail_fidelity: physical.detail_fidelity,
        pixel_spacing_x_m,
        pixel_spacing_y_m,
        relief_amplitude_m,
    }
}

#[cfg(target_arch = "wasm32")]
#[allow(clippy::too_many_arguments)]
pub async fn build_structure_model_async(
    base_color: &RgbImage,
    luminance_hint: Option<&FloatImage>,
    chroma_mask_hint: Option<&FloatImage>,
    lighting_mask_hint: Option<&FloatImage>,
    tile_span: PhysicalTileSpan,
    relief_amplitude_m: f32,
    polarity: EffectiveStructurePolarity,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
    suitability: &SourceSuitabilityReport,
    lit_capture: bool,
) -> StructureModel {
    let owned_lum;
    let lum = match luminance_hint {
        Some(lum) => lum,
        None => {
            owned_lum = luminance(base_color);
            &owned_lum
        }
    };
    let owned_chroma_mask;
    let chroma_mask = match chroma_mask_hint {
        Some(mask) => mask,
        None => {
            owned_chroma_mask =
                chroma_edge_mask_with_backend_async(base_color, backend, backend_usage).await;
            &owned_chroma_mask
        }
    };
    let width = base_color.width();
    let height = base_color.height();
    let owned_lighting_mask;
    let lighting_mask = match lighting_mask_hint {
        Some(mask) => mask,
        None => {
            owned_lighting_mask = FloatImage::new(width, height, 0.0);
            &owned_lighting_mask
        }
    };
    let pixel_spacing_x_m = tile_span.x_m / width.max(1) as f32;
    let pixel_spacing_y_m = tile_span.y_m / height.max(1) as f32;
    let physical = crate::derive::structure_bands::build_physical_structure_model_async(
        lum,
        chroma_mask,
        lighting_mask,
        tile_span,
        relief_amplitude_m,
        polarity,
        backend,
        backend_usage,
        suitability,
        lit_capture,
    )
    .await;

    StructureModel {
        relative_height: physical.relative_height,
        normal_height_m: physical.normal_height_m,
        normal_slope_x: physical.normal_slope_x,
        normal_slope_y: physical.normal_slope_y,
        ao_height_m: physical.ao_height_m,
        microsurface: physical.microsurface,
        detail_fidelity: physical.detail_fidelity,
        pixel_spacing_x_m,
        pixel_spacing_y_m,
        relief_amplitude_m,
    }
}

pub fn luminance(base: &RgbImage) -> FloatImage {
    FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        let rgb = base.get(x, y);
        0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
    })
}

pub fn chroma_edge_mask(base: &RgbImage) -> FloatImage {
    let mut usage = BackendUsage::new(ComputeBackend::Cpu);
    chroma_edge_mask_with_backend(base, ComputeBackend::Cpu, &mut usage)
}

fn chromaticity_channels(base: &RgbImage) -> (FloatImage, FloatImage) {
    let r_ch = FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        let rgb = base.get(x, y);
        let sum = rgb[0] + rgb[1] + rgb[2] + 0.08;
        rgb[0] / sum
    });
    let g_ch = FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        let rgb = base.get(x, y);
        let sum = rgb[0] + rgb[1] + rgb[2] + 0.08;
        rgb[1] / sum
    });
    (r_ch, g_ch)
}

fn combine_chroma_gradient(
    rx: &FloatImage,
    ry: &FloatImage,
    gx: &FloatImage,
    gy: &FloatImage,
    lx: &FloatImage,
    ly: &FloatImage,
) -> FloatImage {
    FloatImage::from_par_fn(rx.width(), rx.height(), |x, y| {
        let cmag = (rx.get(x, y).powi(2)
            + ry.get(x, y).powi(2)
            + gx.get(x, y).powi(2)
            + gy.get(x, y).powi(2))
        .sqrt();
        let lmag = (lx.get(x, y).powi(2) + ly.get(x, y).powi(2)).sqrt();
        let abs_gate = ((cmag - 0.015).max(0.0) / 0.045).clamp(0.0, 1.0);
        let ratio_gate = ((cmag / (lmag + 0.04) - 0.28).max(0.0) / 0.45).clamp(0.0, 1.0);
        (abs_gate * (0.45 + 0.55 * ratio_gate)).clamp(0.0, 1.0)
    })
}

fn finalize_chroma_mask(normalized: &FloatImage, dilated: &FloatImage) -> FloatImage {
    FloatImage::from_par_fn(normalized.width(), normalized.height(), |x, y| {
        normalized
            .get(x, y)
            .max(dilated.get(x, y) * 1.45)
            .clamp(0.0, 1.0)
    })
}

pub fn chroma_edge_mask_with_backend(
    base: &RgbImage,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
) -> FloatImage {
    let (r_ch, g_ch) = chromaticity_channels(base);
    let lum = luminance(base);
    let r_res = scharr_gradients_reported(&r_ch, backend);
    backend_usage.record("structure.chroma_scharr", r_res.executed);
    let g_res = scharr_gradients_reported(&g_ch, backend);
    backend_usage.record("structure.chroma_scharr_g", g_res.executed);
    let l_res = scharr_gradients_reported(&lum, backend);
    backend_usage.record("structure.chroma_scharr_l", l_res.executed);
    let (rx, ry) = r_res.output;
    let (gx, gy) = g_res.output;
    let (lx, ly) = l_res.output;
    let normalized = combine_chroma_gradient(&rx, &ry, &gx, &gy, &lx, &ly);
    let dilated = scale_blur(
        &normalized,
        5.0,
        backend,
        "structure.chroma_mask_blur",
        backend_usage,
    );
    finalize_chroma_mask(&normalized, &dilated)
}

#[cfg(target_arch = "wasm32")]
pub async fn chroma_edge_mask_with_backend_async(
    base: &RgbImage,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
) -> FloatImage {
    let (r_ch, g_ch) = chromaticity_channels(base);
    let lum = luminance(base);
    let r_res =
        crate::filters::scharr_backend::scharr_gradients_reported_async(&r_ch, backend).await;
    backend_usage.record("structure.chroma_scharr", r_res.executed);
    let g_res =
        crate::filters::scharr_backend::scharr_gradients_reported_async(&g_ch, backend).await;
    backend_usage.record("structure.chroma_scharr_g", g_res.executed);
    let l_res =
        crate::filters::scharr_backend::scharr_gradients_reported_async(&lum, backend).await;
    backend_usage.record("structure.chroma_scharr_l", l_res.executed);
    let (rx, ry) = r_res.output;
    let (gx, gy) = g_res.output;
    let (lx, ly) = l_res.output;
    let normalized = combine_chroma_gradient(&rx, &ry, &gx, &gy, &lx, &ly);
    let dilated = crate::filters::physical_blur::scale_blur_async(
        &normalized,
        5.0,
        backend,
        "structure.chroma_mask_blur",
        backend_usage,
    )
    .await;
    finalize_chroma_mask(&normalized, &dilated)
}
