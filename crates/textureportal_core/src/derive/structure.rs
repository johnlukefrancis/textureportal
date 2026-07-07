// Path: crates/textureportal_core/src/derive/structure.rs
// Description: Physical scale-band structure model.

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

pub fn chroma_edge_mask_with_backend(
    base: &RgbImage,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
) -> FloatImage {
    let chroma = FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        let rgb = base.get(x, y);
        let mean = (rgb[0] + rgb[1] + rgb[2]) / 3.0;
        ((rgb[0] - mean).abs() + (rgb[1] - mean).abs() + (rgb[2] - mean).abs()) / 3.0
    });
    let result = scharr_gradients_reported(&chroma, backend);
    backend_usage.record("structure.chroma_scharr", result.executed);
    let (dx, dy) = result.output;
    let magnitude = FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        (dx.get(x, y).powi(2) + dy.get(x, y).powi(2)).sqrt()
    });
    let normalized = normalize_positive(&magnitude);
    let dilated = scale_blur(
        &normalized,
        7.0,
        backend,
        "structure.chroma_mask_blur",
        backend_usage,
    );
    FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        normalized
            .get(x, y)
            .max(dilated.get(x, y) * 2.5)
            .clamp(0.0, 1.0)
    })
}

#[cfg(target_arch = "wasm32")]
pub async fn chroma_edge_mask_with_backend_async(
    base: &RgbImage,
    backend: ComputeBackend,
    backend_usage: &mut BackendUsage,
) -> FloatImage {
    let chroma = FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        let rgb = base.get(x, y);
        let mean = (rgb[0] + rgb[1] + rgb[2]) / 3.0;
        ((rgb[0] - mean).abs() + (rgb[1] - mean).abs() + (rgb[2] - mean).abs()) / 3.0
    });
    let result =
        crate::filters::scharr_backend::scharr_gradients_reported_async(&chroma, backend).await;
    backend_usage.record("structure.chroma_scharr", result.executed);
    let (dx, dy) = result.output;
    let magnitude = FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        (dx.get(x, y).powi(2) + dy.get(x, y).powi(2)).sqrt()
    });
    let normalized = normalize_positive(&magnitude);
    let dilated = crate::filters::physical_blur::scale_blur_async(
        &normalized,
        7.0,
        backend,
        "structure.chroma_mask_blur",
        backend_usage,
    )
    .await;
    FloatImage::from_par_fn(base.width(), base.height(), |x, y| {
        normalized
            .get(x, y)
            .max(dilated.get(x, y) * 2.5)
            .clamp(0.0, 1.0)
    })
}

fn normalize_positive(image: &FloatImage) -> FloatImage {
    let mean = image.data().iter().sum::<f32>() / image.data().len().max(1) as f32;
    let scale = (mean * 4.0).max(1e-5);
    FloatImage::from_par_fn(image.width(), image.height(), |x, y| {
        (image.get(x, y) / scale).clamp(0.0, 1.0)
    })
}
