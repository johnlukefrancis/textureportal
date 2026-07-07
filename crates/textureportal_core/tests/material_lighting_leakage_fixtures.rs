// Path: crates/textureportal_core/tests/material_lighting_leakage_fixtures.rs
// Description: Fixtures separating broad lit-source fields from material structure.

use textureportal_core::core::image::{FloatImage, RgbImage};
use textureportal_core::pipeline::pipeline::derive_maps_from_base;
use textureportal_core::{profile_defaults, MaterialProfileId, SourceMode};

#[test]
fn known_relief_under_broad_directional_lighting_keeps_structure() {
    let source = relief_source(false, false);
    let out = derive_maps_from_base(&source, &lit_ground_intent()).expect("derive");

    assert!(
        out.quality.normal.mean_tilt_deg > 3.0,
        "tilt={} bands={:?}",
        out.quality.normal.mean_tilt_deg,
        out.detail_fidelity.bands
    );
    assert!(
        band_accepted(&out.detail_fidelity.bands, "macro"),
        "bands={:?}",
        out.detail_fidelity.bands
    );
    assert!(stddev(out.height.data()) > 0.015);
    assert!(stddev(out.ao.data()) > 0.008);
    assert!(height_headroom_saturation_pct(&out.height) <= 0.05);
}

#[test]
fn identical_relief_with_cast_shadow_keeps_local_structure_without_shadow_plateau() {
    let source = relief_source(true, false);
    let out = derive_maps_from_base(&source, &lit_ground_intent()).expect("derive");
    let shadow = shadow_mask(source.width(), source.height());

    assert!(
        out.quality.normal.mean_tilt_deg > 2.5,
        "tilt={} bands={:?}",
        out.quality.normal.mean_tilt_deg,
        out.detail_fidelity.bands
    );
    assert!(
        band_accepted(&out.detail_fidelity.bands, "macro"),
        "bands={:?}",
        out.detail_fidelity.bands
    );
    assert!(stddev(out.height.data()) > 0.010);
    assert!(correlation(&out.height, &shadow).abs() < 0.62);
    assert!(height_headroom_saturation_pct(&out.height) <= 0.05);
}

#[test]
fn highlight_only_overlay_does_not_become_geometry_or_roughness() {
    let source = relief_source(false, true);
    let out = derive_maps_from_base(&source, &lit_ground_intent()).expect("derive");

    assert!(out.quality.normal.mean_tilt_deg < 2.0);
    assert!(stddev(out.height.data()) < 0.025);
    assert!(stddev(out.roughness.data()) < 0.012);
}

#[test]
fn broad_brightness_ramp_without_relief_stays_flat() {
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
    let height_stddev = stddev(out.height.data());
    assert!(height_stddev < 0.02, "height_stddev={height_stddev}");
    assert!(stddev(out.roughness.data()) < 0.01);
}

#[test]
fn local_microsurface_detail_survives_under_lighting_gradient() {
    let source = RgbImage::from_fn(224, 160, |x, y| {
        let lighting = 0.68 + 0.24 * x as f32 / 223.0;
        let micro = if ((x / 5) + (y / 7)) % 2 == 0 {
            0.34
        } else {
            0.56
        };
        let v = micro * lighting;
        [v, v, v]
    });
    let out = derive_maps_from_base(&source, &lit_ground_intent()).expect("derive");
    let ramp = FloatImage::from_fn(source.width(), source.height(), |x, _| {
        x as f32 / (source.width() - 1) as f32
    });

    assert!(out.quality.normal.mean_tilt_deg > 2.0);
    assert!(stddev(out.roughness.data()) > 0.006);
    assert!(correlation(&out.roughness, &ramp).abs() < 0.45);
}

#[test]
fn roughness_variation_tracks_microtexture_not_broad_luminance() {
    let source = RgbImage::from_fn(224, 160, |x, y| {
        let lighting = 0.58 + 0.30 * x as f32 / 223.0;
        let micro = if (y / 6) % 2 == 0 { 0.35 } else { 0.58 };
        let v = micro * lighting;
        [v, v, v]
    });
    let out = derive_maps_from_base(&source, &lit_ground_intent()).expect("derive");
    let broad = FloatImage::from_fn(source.width(), source.height(), |x, _| {
        x as f32 / (source.width() - 1) as f32
    });
    let micro = FloatImage::from_fn(source.width(), source.height(), |_, y| {
        let band = (y / 6) % 2;
        let above = ((y.saturating_sub(1)) / 6) % 2;
        let below = (((y + 1).min(source.height() - 1)) / 6) % 2;
        if band != above || band != below {
            1.0
        } else {
            0.0
        }
    });

    assert!(stddev(out.roughness.data()) > 0.006);
    let broad_corr = correlation(&out.roughness, &broad);
    let micro_corr = correlation(&out.roughness, &micro).abs();
    assert!(
        broad_corr.abs() < 0.35,
        "broad_corr={broad_corr} micro_corr={micro_corr}"
    );
    assert!(
        micro_corr > 0.09,
        "broad_corr={broad_corr} micro_corr={micro_corr}"
    );
}

#[test]
fn cast_shadow_over_same_microtexture_does_not_drive_roughness() {
    let source = RgbImage::from_fn(224, 160, |x, y| {
        let lighting = 0.72 + 0.06 * x as f32 / 223.0;
        let micro = if ((x / 5) + (y / 7)) % 2 == 0 {
            0.36
        } else {
            0.58
        };
        let shadow = if (82..150).contains(&x) { 0.56 } else { 1.0 };
        let v = micro * lighting * shadow;
        [v, v, v]
    });
    let out = derive_maps_from_base(&source, &lit_ground_intent()).expect("derive");
    let shadow = shadow_mask(source.width(), source.height());
    let shadow_mean = masked_mean(&out.roughness, &shadow, true);
    let lit_mean = masked_mean(&out.roughness, &shadow, false);
    let shadow_corr = correlation(&out.roughness, &shadow).abs();

    assert!(
        stddev(out.roughness.data()) > 0.006,
        "roughness_stddev={} bands={:?}",
        stddev(out.roughness.data()),
        out.detail_fidelity.bands
    );
    assert!(
        (shadow_mean - lit_mean).abs() < 0.012,
        "shadow_mean={shadow_mean} lit_mean={lit_mean} shadow_corr={shadow_corr}"
    );
    assert!(
        shadow_corr < 0.22,
        "shadow_mean={shadow_mean} lit_mean={lit_mean} shadow_corr={shadow_corr}"
    );
}

#[test]
fn lit_terrain_roughness_prefers_meso_material_continuity_over_square_micro_cells() {
    let source = RgbImage::from_fn(256, 192, |x, y| {
        let fx = x as f32 / 255.0;
        let fy = y as f32 / 191.0;
        let lighting = 0.64 + 0.22 * fx;
        let meso = 0.5
            + 0.25 * (std::f32::consts::TAU * (2.1 * fx + 0.35 * fy)).sin()
            + 0.20 * (std::f32::consts::TAU * (0.45 * fx + 2.7 * fy)).cos();
        let cells = if ((x / 5) + (y / 6)) % 2 == 0 {
            0.085
        } else {
            -0.085
        };
        let v = (meso + cells).clamp(0.08, 0.92) * lighting;
        [v, v, v]
    });
    let out = derive_maps_from_base(&source, &lit_ground_intent()).expect("derive");
    let meso = FloatImage::from_fn(source.width(), source.height(), |x, y| {
        let fx = x as f32 / (source.width() - 1) as f32;
        let fy = y as f32 / (source.height() - 1) as f32;
        0.5 + 0.25 * (std::f32::consts::TAU * (2.1 * fx + 0.35 * fy)).sin()
            + 0.20 * (std::f32::consts::TAU * (0.45 * fx + 2.7 * fy)).cos()
    });
    let cells = FloatImage::from_fn(source.width(), source.height(), |x, y| {
        if ((x / 5) + (y / 6)) % 2 == 0 {
            1.0
        } else {
            0.0
        }
    });

    let meso_corr = correlation(&out.roughness, &meso).abs();
    let cell_corr = correlation(&out.roughness, &cells).abs();
    let roughness_stddev = stddev(out.roughness.data());
    assert!(
        roughness_stddev > 0.010,
        "roughness_stddev={roughness_stddev} meso_corr={meso_corr} cell_corr={cell_corr} bands={:?}",
        out.detail_fidelity.bands
    );
    assert!(
        meso_corr > cell_corr * 1.5,
        "meso_corr={meso_corr} cell_corr={cell_corr}"
    );
}

fn lit_ground_intent() -> textureportal_core::SurfaceIntent {
    let mut intent = profile_defaults(MaterialProfileId::MatteGround);
    intent.source_mode = SourceMode::LitCapture;
    intent
}

fn band_accepted(
    bands: &[textureportal_core::config::detail_fidelity::DetailBandRecord],
    name: &str,
) -> bool {
    bands.iter().any(|band| band.band == name && band.accepted)
}

fn relief_source(with_shadow: bool, highlight_only: bool) -> RgbImage {
    RgbImage::from_fn(224, 160, |x, y| {
        let lighting = 0.66 + 0.22 * x as f32 / 223.0;
        let relief = if highlight_only {
            0.44
        } else {
            let fx = std::f32::consts::TAU * x as f32 / 224.0;
            let fy = std::f32::consts::TAU * y as f32 / 160.0;
            let local = if ((x / 10) + (y / 12)) % 2 == 0 {
                0.055
            } else {
                -0.055
            };
            0.50 + 0.20 * fx.sin() + 0.11 * (4.0 * fx + 3.0 * fy).sin() + local
        };
        let shadow = if with_shadow && x > 82 && x < 150 {
            0.58
        } else {
            1.0
        };
        let highlight = if highlight_only && (84..140).contains(&x) && (52..108).contains(&y) {
            1.0
        } else {
            relief * lighting * shadow
        };
        let v = highlight.clamp(0.0, 1.0);
        [v, v, v]
    })
}

fn shadow_mask(width: usize, height: usize) -> FloatImage {
    FloatImage::from_fn(
        width,
        height,
        |x, _| {
            if x > 82 && x < 150 {
                1.0
            } else {
                0.0
            }
        },
    )
}

fn masked_mean(image: &FloatImage, mask: &FloatImage, inside: bool) -> f32 {
    let mut sum = 0.0;
    let mut count = 0usize;
    for (value, mask_value) in image.data().iter().zip(mask.data()) {
        if (*mask_value >= 0.5) == inside {
            sum += *value;
            count += 1;
        }
    }
    sum / count.max(1) as f32
}

fn height_headroom_saturation_pct(height: &FloatImage) -> f32 {
    let count = height
        .data()
        .iter()
        .filter(|value| **value <= 0.0601 || **value >= 0.9399)
        .count();
    count as f32 * 100.0 / height.data().len().max(1) as f32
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
