// Path: crates/textureportal_core/tests/material_adversarial_fixtures.rs
// Description: Adversarial fixtures for PBR map coherence and lighting leakage.

use textureportal_core::core::image::{FloatImage, RgbImage};
use textureportal_core::derive::{ao, roughness};
use textureportal_core::pipeline::pipeline::derive_maps_from_base;
use textureportal_core::{
    profile_defaults, MaterialProfileId, RoughnessPrior, SourceMode, SurfaceIntent,
};

const HEIGHT_LOW_RAIL: f32 = 0.06;
const HEIGHT_HIGH_RAIL: f32 = 0.94;

#[test]
fn broad_lighting_gradient_only_stays_out_of_geometry_and_roughness() {
    let source = RgbImage::from_fn(256, 160, |x, _| {
        let v = 0.22 + 0.56 * x as f32 / 255.0;
        [v, v, v]
    });
    let mut intent = profile_defaults(MaterialProfileId::DryWood);
    intent.source_mode = SourceMode::LitCapture;
    let out = derive_maps_from_base(&source, &intent).expect("derive");

    assert!(
        out.quality.normal.mean_tilt_deg < 1.5,
        "tilt={} bands={:?}",
        out.quality.normal.mean_tilt_deg,
        out.detail_fidelity.bands
    );
    assert!(height_headroom_saturation_pct(&out.height) <= 0.05);
    assert!(stddev(out.roughness.data()) < 0.01);
}

#[test]
fn cast_shadow_and_highlight_only_are_low_confidence_not_relief() {
    let source = RgbImage::from_fn(192, 192, |x, y| {
        if x < 80 {
            [0.24, 0.24, 0.24]
        } else if (112..156).contains(&x) && (64..128).contains(&y) {
            [1.0, 0.98, 0.94]
        } else {
            [0.48, 0.48, 0.48]
        }
    });
    let mut intent = profile_defaults(MaterialProfileId::DryWood);
    intent.source_mode = SourceMode::LitCapture;
    let out = derive_maps_from_base(&source, &intent).expect("derive");

    assert!(out.effective_intent.source_confidence < 0.75);
    assert!(
        out.quality.normal.mean_tilt_deg < 2.0,
        "tilt={} warnings={:?} bands={:?}",
        out.quality.normal.mean_tilt_deg,
        out.effective_intent.warnings,
        out.detail_fidelity.bands
    );
    assert!(height_headroom_saturation_pct(&out.height) <= 0.05);
}

#[test]
fn low_confidence_lit_source_caps_roughness_variation() {
    let source = RgbImage::from_fn(192, 160, |x, y| {
        let lighting = 0.62 + 0.26 * x as f32 / 191.0;
        let dense = if ((x / 4) + (y / 5)) % 2 == 0 {
            0.18
        } else {
            0.92
        };
        let clipped = if (x + y) % 19 == 0 { 1.0 } else { dense };
        let v = (clipped * lighting).clamp(0.0, 1.0);
        [v, v, v]
    });
    let mut intent = profile_defaults(MaterialProfileId::MatteGround);
    intent.source_mode = SourceMode::LitCapture;
    let out = derive_maps_from_base(&source, &intent).expect("derive");

    assert!(out.source_suitability.map_confidence("Roughness") < 0.35);
    let roughness_stddev = stddev(out.roughness.data());
    assert!(
        roughness_stddev > 0.006,
        "roughness_stddev={roughness_stddev} confidence={}",
        out.source_suitability.map_confidence("Roughness")
    );
    assert!(
        roughness_stddev < 0.030,
        "roughness_stddev={roughness_stddev} confidence={}",
        out.source_suitability.map_confidence("Roughness")
    );
}

#[test]
fn equal_luminance_pigment_edge_does_not_create_maps() {
    let source = RgbImage::from_fn(192, 128, |x, _| {
        if x < 96 {
            [0.2, 0.5, 0.2]
        } else {
            [0.5, 0.3805, 0.5]
        }
    });
    let out = derive_maps_from_base(&source, &SurfaceIntent::default()).expect("derive");

    assert!(out.quality.normal.mean_tilt_deg < 2.0);
    assert!(stddev(out.roughness.data()) < 0.01);
    assert!(out
        .ao
        .data()
        .iter()
        .all(|value| (*value - 1.0).abs() < 1e-6));
}

#[test]
fn bright_declared_albedo_is_not_penalized_as_highlight() {
    let source = RgbImage::from_fn(192, 128, |x, y| {
        let wave = (std::f32::consts::TAU * x as f32 / 192.0).sin() * 0.07;
        let tile = if ((x / 8) + (y / 8)) % 2 == 0 {
            0.04
        } else {
            -0.04
        };
        let v = (0.86 + wave + tile).clamp(0.0, 0.96);
        [v, v, v]
    });
    let mut intent = profile_defaults(MaterialProfileId::DryWood);
    intent.source_mode = SourceMode::Albedo;
    let out = derive_maps_from_base(&source, &intent).expect("derive");

    assert!(out.source_suitability.metric_confidence("highlight_pixels") >= 0.99);
    assert!(
        out.quality.normal.mean_tilt_deg > 2.0,
        "tilt={} bands={:?}",
        out.quality.normal.mean_tilt_deg,
        out.detail_fidelity.bands
    );
    assert!(stddev(out.height.data()) > 0.01);
}

#[test]
fn lit_material_detail_survives_without_promoting_broad_lighting() {
    let source = RgbImage::from_fn(192, 128, |x, y| {
        let illumination = 0.72 + 0.22 * (std::f32::consts::TAU * x as f32 / 192.0).sin();
        let detail = if ((x / 6) + (y / 6)) % 2 == 0 {
            0.34
        } else {
            0.54
        };
        let rgb = detail * illumination;
        [rgb, rgb, rgb]
    });
    let mut intent = profile_defaults(MaterialProfileId::DryWood);
    intent.source_mode = SourceMode::LitCapture;
    let out = derive_maps_from_base(&source, &intent).expect("derive");

    assert!(
        out.quality.normal.mean_tilt_deg > 2.0,
        "tilt={} bands={:?}",
        out.quality.normal.mean_tilt_deg,
        out.detail_fidelity.bands
    );
    assert!(stddev(out.height.data()) > 0.01);
    assert!(height_luminance_corr(&out.height, &source).abs() < 0.8);
}

#[test]
fn large_tile_seam_crossing_ao_remains_wrapped() {
    let height = FloatImage::from_fn(1024, 160, |x, y| {
        let wrapped_x = x.min(1024 - x) as f32;
        let dy = y as f32 - 80.0;
        if wrapped_x < 24.0 && dy.abs() < 22.0 {
            -0.025 * (1.0 - wrapped_x / 24.0).max(0.0) * (1.0 - dy.abs() / 22.0).max(0.0)
        } else {
            0.0
        }
    });
    let ao = ao::ao_from_physical_height(&height, 1.0 / 1024.0, 1.0 / 160.0, 0.08);
    let seam = mean_vertical_abs_delta(&ao, 0, ao.width() - 1);
    let interior = (mean_vertical_abs_delta(&ao, 1, 2)
        + mean_vertical_abs_delta(&ao, ao.width() - 3, ao.width() - 2))
        * 0.5;

    assert!(seam <= 0.02, "seam={seam}");
    assert!(
        seam <= interior * 1.25 + 1e-6,
        "seam={seam} interior={interior}"
    );
    assert!(ao.get(0, 80) + 0.04 < ao.get(128, 80));
}

#[test]
fn height_composition_preserves_encoded_headroom() {
    let source = RgbImage::from_fn(320, 192, |x, y| {
        let fx = std::f32::consts::TAU * x as f32 / 320.0;
        let fy = std::f32::consts::TAU * y as f32 / 192.0;
        let v = 0.48 + 0.22 * fx.sin() + 0.12 * (4.0 * fx + 2.0 * fy).sin();
        [v.clamp(0.0, 1.0), v.clamp(0.0, 1.0), v.clamp(0.0, 1.0)]
    });
    let out = derive_maps_from_base(&source, &profile_defaults(MaterialProfileId::MatteGround))
        .expect("derive");

    assert!(height_headroom_saturation_pct(&out.height) <= 0.05);
    assert!(out.quality.normal.mean_tilt_deg > 2.0);
}

#[test]
fn roughness_variation_uses_microtexture_not_broad_luminance() {
    let micro = FloatImage::from_fn(192, 128, |x, y| {
        let fy = std::f32::consts::TAU * y as f32 / 127.0;
        let strength = 0.08 + 0.22 * (0.5 + 0.5 * (fy * 2.0).sin());
        if ((x / 5) + (y / 7)) % 2 == 0 {
            0.5 - strength
        } else {
            0.5 + strength
        }
    });
    let roughness = roughness::roughness_from_microsurface_physical(
        &micro,
        RoughnessPrior {
            baseline: 0.7,
            variation: 0.18,
        },
        0.01,
        1.0 / 192.0,
        1.0 / 128.0,
    );
    let broad_luminance = FloatImage::from_fn(192, 128, |x, _| x as f32 / 191.0);
    let micro_strength = FloatImage::from_fn(192, 128, |_, y| {
        let fy = std::f32::consts::TAU * y as f32 / 127.0;
        0.08 + 0.22 * (0.5 + 0.5 * (fy * 2.0).sin())
    });

    let roughness_stddev = stddev(roughness.data());
    let strength_corr = correlation(&roughness, &micro_strength).abs();
    let broad_corr = correlation(&roughness, &broad_luminance).abs();

    assert!(
        roughness_stddev > 0.005,
        "roughness_stddev={roughness_stddev} strength_corr={strength_corr} broad_corr={broad_corr}"
    );
    assert!(strength_corr > 0.18);
    assert!(broad_corr < 0.2);
}

fn height_headroom_saturation_pct(height: &FloatImage) -> f32 {
    let count = height
        .data()
        .iter()
        .filter(|value| **value <= HEIGHT_LOW_RAIL + 0.0001 || **value >= HEIGHT_HIGH_RAIL - 0.0001)
        .count();
    count as f32 * 100.0 / height.data().len().max(1) as f32
}

fn height_luminance_corr(height: &FloatImage, source: &RgbImage) -> f32 {
    let lum = FloatImage::from_fn(source.width(), source.height(), |x, y| {
        let rgb = source.get(x, y);
        0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
    });
    correlation(height, &lum)
}

fn correlation(a: &FloatImage, b: &FloatImage) -> f32 {
    let mean_a = mean(a.data());
    let mean_b = mean(b.data());
    let mut num = 0.0;
    let mut aa = 0.0;
    let mut bb = 0.0;
    for (left, right) in a.data().iter().zip(b.data()) {
        let da = *left - mean_a;
        let db = *right - mean_b;
        num += da * db;
        aa += da * da;
        bb += db * db;
    }
    if aa <= 1e-12 || bb <= 1e-12 {
        0.0
    } else {
        num / (aa * bb).sqrt()
    }
}

fn mean_vertical_abs_delta(image: &FloatImage, ax: usize, bx: usize) -> f32 {
    let mut sum = 0.0;
    for y in 0..image.height() {
        sum += (image.get(ax, y) - image.get(bx, y)).abs();
    }
    sum / image.height().max(1) as f32
}

fn stddev(values: &[f32]) -> f32 {
    let mean = mean(values);
    let variance = values
        .iter()
        .map(|value| {
            let delta = *value - mean;
            delta * delta
        })
        .sum::<f32>()
        / values.len().max(1) as f32;
    variance.sqrt()
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len().max(1) as f32
}
