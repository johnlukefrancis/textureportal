// Path: crates/textureportal_core/tests/material_fidelity_detail_bands.rs
// Description: Detail-band extension for the versioned material-fidelity benchmark.

use textureportal_core::core::image::RgbImage;
use textureportal_core::pipeline::pipeline::derive_maps_from_base;
use textureportal_core::{
    SourceSuitabilityLevel, StructurePolarity, SurfaceIntent, MATERIAL_FIDELITY_BENCHMARK_VERSION,
};

const BENCHMARK_VERSION: &str = "material_fidelity_benchmark_v1";
const MICRO_SLOPE_ENERGY_MIN: f32 = 0.025;
const LAYERED_HIGH_FREQ_GAIN_MIN: f32 = 1.35;
const PIGMENT_EDGE_TILT_MAX_DEG: f32 = 2.0;
const NOISE_TILT_MAX_DEG: f32 = 3.5;

#[test]
fn layered_physical_structure_retains_macro_meso_and_micro_bands() {
    assert_eq!(BENCHMARK_VERSION, MATERIAL_FIDELITY_BENCHMARK_VERSION);
    let layered = layered_relief_source(256, true);
    let macro_only = layered_relief_source(256, false);
    let intent = explicit_light_high_intent();
    let out = derive_maps_from_base(&layered, &intent).expect("layered derive");
    let macro_out = derive_maps_from_base(&macro_only, &intent).expect("macro derive");

    for band in ["macro", "meso", "micro"] {
        let record = out
            .detail_fidelity
            .bands
            .iter()
            .find(|record| record.band == band)
            .expect("band record");
        assert!(record.accepted, "{band} band was rejected: {record:?}");
    }
    let micro = out
        .detail_fidelity
        .bands
        .iter()
        .find(|record| record.band == "micro")
        .expect("micro record");
    assert!(micro.slope_energy >= MICRO_SLOPE_ENERGY_MIN);
    assert!(
        normal_high_frequency(&out.normal)
            >= normal_high_frequency(&macro_out.normal) * LAYERED_HIGH_FREQ_GAIN_MIN
    );
}

#[test]
fn pigment_edges_and_sensor_noise_do_not_get_promoted_to_structure() {
    let pigment = RgbImage::from_fn(256, 128, |x, _| {
        if x < 128 {
            [0.2, 0.5, 0.2]
        } else {
            [0.5, 0.3805, 0.5]
        }
    });
    let pigment_out = derive_maps_from_base(&pigment, &explicit_light_high_intent())
        .expect("pigment-only derive");
    assert!(pigment_out.quality.normal.mean_tilt_deg <= PIGMENT_EDGE_TILT_MAX_DEG);

    let noise = RgbImage::from_fn(256, 256, |x, y| {
        let value = 0.45 + deterministic_noise(x, y) * 0.045;
        [value, value, value]
    });
    let noise_out =
        derive_maps_from_base(&noise, &explicit_light_high_intent()).expect("noise derive");
    let micro = noise_out
        .detail_fidelity
        .bands
        .iter()
        .find(|record| record.band == "micro")
        .expect("micro record");
    assert!(!micro.accepted, "noise micro band was accepted: {micro:?}");
    assert!(noise_out.quality.normal.mean_tilt_deg <= NOISE_TILT_MAX_DEG);
}

#[test]
fn degraded_sources_report_limited_or_insufficient_suitability() {
    let blurred = RgbImage::from_fn(256, 256, |x, _| {
        let v = 0.5 + 0.25 * (std::f32::consts::TAU * x as f32 / 256.0).sin();
        [v, v, v]
    });
    let blurred_out =
        derive_maps_from_base(&blurred, &explicit_light_high_intent()).expect("blurred derive");
    assert_ne!(
        blurred_out.source_suitability.maps[1].level,
        SourceSuitabilityLevel::Sufficient
    );
    assert!(blurred_out
        .source_suitability
        .warnings
        .iter()
        .any(|warning| warning == "blur"));

    let low_resolution = layered_relief_source(48, true);
    let low_out = derive_maps_from_base(&low_resolution, &explicit_light_high_intent())
        .expect("low-resolution derive");
    assert_eq!(
        low_out.source_suitability.overall,
        SourceSuitabilityLevel::Insufficient
    );
}

fn explicit_light_high_intent() -> SurfaceIntent {
    SurfaceIntent {
        structure_polarity: StructurePolarity::LightIsHigh,
        relief_amplitude_m: 0.055,
        ..Default::default()
    }
}

fn layered_relief_source(size: usize, include_detail: bool) -> RgbImage {
    RgbImage::from_fn(size, size, |x, y| {
        let px = x as f32 / size as f32;
        let py = y as f32 / size as f32;
        let macro_wave = 0.16 * (std::f32::consts::TAU * px).sin();
        let meso_wave = if include_detail {
            0.07 * (std::f32::consts::TAU * px * 8.0).sin()
        } else {
            0.0
        };
        let micro_wave = if include_detail {
            0.035
                * ((std::f32::consts::TAU * px * 31.0).sin()
                    * (std::f32::consts::TAU * py * 19.0).cos())
        } else {
            0.0
        };
        let v = (0.5 + macro_wave + meso_wave + micro_wave).clamp(0.04, 0.96);
        [v, v, v]
    })
}

fn normal_high_frequency(normal: &RgbImage) -> f32 {
    let mut total = 0.0;
    for y in 1..normal.height() {
        for x in 1..normal.width() {
            let here = decode_normal(normal.get(x, y));
            let left = decode_normal(normal.get(x - 1, y));
            let up = decode_normal(normal.get(x, y - 1));
            total += (here[0] - left[0]).abs() + (here[1] - up[1]).abs();
        }
    }
    total / ((normal.width() - 1) * (normal.height() - 1)).max(1) as f32
}

fn deterministic_noise(x: usize, y: usize) -> f32 {
    let mut value = (x as u32).wrapping_mul(747_796_405) ^ (y as u32).wrapping_mul(2_891_336_453);
    value = (value ^ (value >> 16)).wrapping_mul(2_246_822_519);
    let unit = (value ^ (value >> 13)) as f32 / u32::MAX as f32;
    unit * 2.0 - 1.0
}

fn decode_normal(rgb: [f32; 3]) -> [f32; 3] {
    [rgb[0] * 2.0 - 1.0, rgb[1] * 2.0 - 1.0, rgb[2] * 2.0 - 1.0]
}
