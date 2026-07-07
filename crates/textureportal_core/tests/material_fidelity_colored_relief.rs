// Path: crates/textureportal_core/tests/material_fidelity_colored_relief.rs
// Description: Colored-relief fidelity fixtures for local source evidence.

use textureportal_core::core::image::RgbImage;
use textureportal_core::pipeline::pipeline::{derive_maps_from_base, DerivedMaps};
use textureportal_core::{SourceMode, StructurePolarity, SurfaceIntent};

const HEIGHT_MAE_MAX: f32 = 0.035;
const NORMAL_MEAN_ANGLE_MAX_DEG: f32 = 3.0;
const NORMAL_P95_ANGLE_MAX_DEG: f32 = 7.0;
const PIGMENT_HALF_TILT_MAX_DEG: f32 = 2.0;
const LIGHTING_GRADIENT_TILT_MAX_DEG: f32 = 1.5;

#[test]
fn colored_layered_relief_matches_grayscale_geometry_reference() {
    let gray = layered_relief_source(256, false);
    let colored = layered_relief_source(256, true);
    let intent = explicit_light_high_intent();
    let gray_out = derive_maps_from_base(&gray, &intent).expect("gray relief");
    let colored_out = derive_maps_from_base(&colored, &intent).expect("colored relief");

    let height_mae = height_mae(&gray_out, &colored_out);
    assert!(
        height_mae <= HEIGHT_MAE_MAX,
        "height MAE {height_mae} exceeded {HEIGHT_MAE_MAX}"
    );
    let (mean_angle, p95_angle) = normal_error(&gray_out, &colored_out);
    assert!(mean_angle <= NORMAL_MEAN_ANGLE_MAX_DEG);
    assert!(p95_angle <= NORMAL_P95_ANGLE_MAX_DEG);
    for band in ["macro", "meso", "micro"] {
        let record = colored_out
            .detail_fidelity
            .bands
            .iter()
            .find(|record| record.band == band)
            .expect("colored band record");
        assert!(record.accepted, "colored {band} band rejected: {record:?}");
    }
}

#[test]
fn mixed_pigment_and_colored_relief_suppresses_only_pigment_side() {
    let mixed = RgbImage::from_fn(256, 128, |x, y| {
        if x < 128 {
            equal_luma_hue(0.42, ((x / 8 + y / 8) % 2) as f32 * 2.0 - 1.0)
        } else {
            let local_x = (x - 128) as f32 / 128.0;
            let py = y as f32 / 128.0;
            let relief = (0.46
                + 0.17 * (std::f32::consts::TAU * local_x).sin()
                + 0.08 * (std::f32::consts::TAU * py * 6.0).cos())
            .clamp(0.14, 0.86);
            equal_luma_hue(
                relief,
                (std::f32::consts::TAU * (py * 5.0 + local_x * 2.0)).sin(),
            )
        }
    });
    let out = derive_maps_from_base(&mixed, &explicit_light_high_intent()).expect("mixed relief");

    assert!(mean_tilt_region(&out, 16, 104) <= PIGMENT_HALF_TILT_MAX_DEG);
    let pigment_height_range = height_range_region(&out, 16, 104);
    assert!(
        pigment_height_range <= 0.025,
        "pigment half height range {pigment_height_range}"
    );
    assert!(mean_tilt_region(&out, 140, 255) >= 4.0);
    assert!(height_range_region(&out, 140, 255) >= 0.08);
}

#[test]
fn lighting_gradient_and_compression_artifacts_stay_flat() {
    let lit_gradient = RgbImage::from_fn(192, 128, |x, _| {
        let light = 0.34 + 0.38 * x as f32 / 191.0;
        [light, light, light]
    });
    let lit_out = derive_maps_from_base(
        &lit_gradient,
        &SurfaceIntent {
            source_mode: SourceMode::LitCapture,
            structure_polarity: StructurePolarity::LightIsHigh,
            ..Default::default()
        },
    )
    .expect("lighting gradient");
    assert!(lit_out.quality.normal.mean_tilt_deg <= LIGHTING_GRADIENT_TILT_MAX_DEG);

    let block_artifact = RgbImage::from_fn(256, 256, |x, y| {
        let grid = if x % 8 == 0 || y % 8 == 0 { 0.018 } else { 0.0 };
        let v = 0.46 + grid;
        [v, v, v]
    });
    let block_out =
        derive_maps_from_base(&block_artifact, &explicit_light_high_intent()).expect("block grid");
    assert!(block_out
        .source_suitability
        .warnings
        .iter()
        .any(|warning| warning == "compression_ringing"));
    assert!(block_out.quality.normal.mean_tilt_deg <= 2.0);
}

fn explicit_light_high_intent() -> SurfaceIntent {
    SurfaceIntent {
        source_mode: SourceMode::Albedo,
        structure_polarity: StructurePolarity::LightIsHigh,
        relief_amplitude_m: 0.055,
        ..Default::default()
    }
}

fn layered_relief_source(size: usize, colored: bool) -> RgbImage {
    RgbImage::from_fn(size, size, |x, y| {
        let px = x as f32 / size as f32;
        let py = y as f32 / size as f32;
        let relief = (0.5
            + 0.16 * (std::f32::consts::TAU * px).sin()
            + 0.07 * (std::f32::consts::TAU * px * 8.0).sin()
            + 0.035
                * ((std::f32::consts::TAU * px * 31.0).sin()
                    * (std::f32::consts::TAU * py * 19.0).cos()))
        .clamp(0.14, 0.86);
        if colored {
            let hue = (std::f32::consts::TAU * (px * 3.0 + py * 7.0)).sin();
            equal_luma_hue(relief, hue)
        } else {
            [relief, relief, relief]
        }
    })
}

fn equal_luma_hue(luma: f32, hue: f32) -> [f32; 3] {
    let delta = hue * 0.10;
    [
        (luma + delta).clamp(0.0, 1.0),
        (luma - delta * 0.2126 / 0.7152).clamp(0.0, 1.0),
        luma,
    ]
}

fn height_mae(reference: &DerivedMaps, candidate: &DerivedMaps) -> f32 {
    reference
        .height
        .data()
        .iter()
        .zip(candidate.height.data())
        .map(|(a, b)| (a - b).abs())
        .sum::<f32>()
        / reference.height.data().len().max(1) as f32
}

fn normal_error(reference: &DerivedMaps, candidate: &DerivedMaps) -> (f32, f32) {
    let mut angles: Vec<f32> = (0..reference.normal.height())
        .flat_map(|y| {
            (0..reference.normal.width()).map(move |x| {
                angle_deg(
                    decode_normal(reference.normal.get(x, y)),
                    decode_normal(candidate.normal.get(x, y)),
                )
            })
        })
        .collect();
    angles.sort_by(|a, b| a.total_cmp(b));
    let mean = angles.iter().sum::<f32>() / angles.len().max(1) as f32;
    let p95 = angles[((angles.len().saturating_sub(1)) as f32 * 0.95).round() as usize];
    (mean, p95)
}

fn mean_tilt_region(out: &DerivedMaps, x_start: usize, x_end: usize) -> f32 {
    let mut total = 0.0;
    let mut count = 0usize;
    for y in 0..out.normal.height() {
        for x in x_start..=x_end {
            let n = decode_normal(out.normal.get(x, y));
            total += n[2].clamp(-1.0, 1.0).acos().to_degrees();
            count += 1;
        }
    }
    total / count.max(1) as f32
}

fn height_range_region(out: &DerivedMaps, x_start: usize, x_end: usize) -> f32 {
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for y in 0..out.height.height() {
        for x in x_start..=x_end {
            let v = out.height.get(x, y);
            min_v = min_v.min(v);
            max_v = max_v.max(v);
        }
    }
    max_v - min_v
}

fn decode_normal(rgb: [f32; 3]) -> [f32; 3] {
    [rgb[0] * 2.0 - 1.0, rgb[1] * 2.0 - 1.0, rgb[2] * 2.0 - 1.0]
}

fn angle_deg(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    dot.acos().to_degrees()
}
