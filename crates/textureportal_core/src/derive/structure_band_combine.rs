// Path: crates/textureportal_core/src/derive/structure_band_combine.rs
// Description: Composition helpers for physical structure-band outputs.

use crate::core::image::FloatImage;
use crate::derive::structure_bands::BandOutput;

pub(super) fn combine_height(width: usize, height: usize, bands: &[BandOutput]) -> FloatImage {
    let denominator = bands
        .iter()
        .filter(|band| band.record.band != "micro" && band.record.accepted && band.height_authority)
        .map(|band| band.height_scale_m)
        .sum::<f32>()
        .max(1e-7);
    FloatImage::from_par_fn(width, height, |x, y| {
        let physical_height_m = bands
            .iter()
            .filter(|band| {
                band.record.band != "micro" && band.record.accepted && band.height_authority
            })
            .map(|band| band.relative.get(x, y) * band.height_scale_m)
            .sum::<f32>();
        (physical_height_m / denominator * 0.92).clamp(-0.98, 0.98)
    })
}

pub(super) fn combine_normal_height(
    width: usize,
    height: usize,
    bands: &[BandOutput],
) -> FloatImage {
    FloatImage::from_par_fn(width, height, |x, y| {
        bands.iter().map(|band| band.height_m.get(x, y)).sum()
    })
}

pub(super) fn combine_slopes(
    width: usize,
    height: usize,
    bands: &[BandOutput],
    x_axis: bool,
) -> FloatImage {
    FloatImage::from_par_fn(width, height, |x, y| {
        bands
            .iter()
            .map(|band| {
                if x_axis {
                    band.slope_x.get(x, y)
                } else {
                    band.slope_y.get(x, y)
                }
            })
            .sum()
    })
}

pub(super) fn combine_ao_height(width: usize, height: usize, bands: &[BandOutput]) -> FloatImage {
    FloatImage::from_par_fn(width, height, |x, y| {
        bands.iter().map(|band| band.height_m.get(x, y)).sum()
    })
}

pub(super) fn combine_microsurface(
    width: usize,
    height: usize,
    bands: &[BandOutput],
) -> FloatImage {
    FloatImage::from_par_fn(width, height, |x, y| {
        bands
            .iter()
            .filter(|band| band.record.accepted)
            .map(|band| {
                band.relative.get(x, y).abs()
                    * band_weight(band.record.confidence, band.record.accepted)
                    * band.microsurface_factor
            })
            .sum::<f32>()
            .clamp(0.0, 1.0)
    })
}

pub(super) fn band_weight(confidence: f32, accepted: bool) -> f32 {
    if accepted {
        (0.5 + confidence * 0.5).clamp(0.0, 1.0)
    } else {
        0.0
    }
}
