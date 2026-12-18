use textureportal_core::core::image::{FloatImage, RgbImage};
use textureportal_core::derive::{ao, normal, roughness};
use textureportal_core::pack::orm::pack_orm;
use textureportal_core::pipeline::pipeline::derive_maps_from_base;
use textureportal_core::{
    profile_defaults, ComputeBackend, MaterialProfileId, MaterialSemantics, RoughnessPrior,
    SourceMode, StructurePolarity, SurfaceIntent,
};

fn decode_normal(rgb: [f32; 3]) -> [f32; 3] {
    [rgb[0] * 2.0 - 1.0, rgb[1] * 2.0 - 1.0, rgb[2] * 2.0 - 1.0]
}

fn angle_deg(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    dot.acos().to_degrees()
}

fn assert_all_close(values: &[f32], expected: f32, eps: f32) {
    for value in values {
        assert!((*value - expected).abs() <= eps, "{value} != {expected}");
    }
}

#[test]
fn flat_fixture_outputs_neutral_contract() {
    let base = RgbImage::new(32, 32, [0.45, 0.36, 0.25]);
    let out = derive_maps_from_base(&base, &SurfaceIntent::default()).expect("derive");
    assert_all_close(out.height.data(), 0.5, 1e-6);
    assert_all_close(out.ao.data(), 1.0, 1e-6);
    assert_all_close(out.roughness.data(), 0.65, 1e-6);
    assert_all_close(out.metallic.data(), 0.0, 1e-6);
    let n = out.normal.get(8, 8);
    assert!((n[0] - 0.5).abs() < 1e-6);
    assert!((n[1] - 0.5).abs() < 1e-6);
    assert!((n[2] - 1.0).abs() < 1e-6);
}

#[test]
fn physical_ramp_normal_matches_analytic_slope() {
    let spacing = 0.01;
    let slope = 0.25;
    let height = FloatImage::from_fn(64, 8, |x, _| x as f32 * spacing * slope);
    let normals = normal::normal_from_physical_height(&height, spacing, spacing);
    let center = decode_normal(normals.get(32, 4));
    let inv_len = (slope * slope + 1.0f32).sqrt().recip();
    let expected = [-slope * inv_len, 0.0, inv_len];
    assert!((center[0] - expected[0]).abs() <= 0.025);
    assert!((center[1] - expected[1]).abs() <= 0.025);
    assert!((center[2] - expected[2]).abs() <= 0.025);
}

#[test]
fn pipeline_bump_follows_directx_convention() {
    let size = 128usize;
    let bump = RgbImage::from_fn(size, size, |x, y| {
        let fx = (x as f32 / size as f32) * std::f32::consts::TAU * 3.0;
        let fy = (y as f32 / size as f32) * std::f32::consts::TAU * 3.0;
        let v = 0.5 + 0.35 * fx.sin() * fy.sin();
        [v, v, v]
    });
    let mut intent = profile_defaults(MaterialProfileId::MatteStone);
    intent.source_mode = SourceMode::Albedo;
    intent.structure_polarity = StructurePolarity::LightIsHigh;
    intent.compute_backend = ComputeBackend::Cpu;
    let out = derive_maps_from_base(&bump, &intent).expect("derive");
    let mut dot_x = 0.0f64;
    let mut dot_y_dx = 0.0f64;
    for y in 1..(size - 1) {
        for x in 1..(size - 1) {
            let dh_dx = (out.height.get(x + 1, y) - out.height.get(x - 1, y)) as f64;
            let dh_dy = (out.height.get(x, y + 1) - out.height.get(x, y - 1)) as f64;
            let n = decode_normal(out.normal.get(x, y));
            dot_x += -dh_dx * n[0] as f64;
            dot_y_dx += -dh_dy * n[1] as f64;
        }
    }
    assert!(dot_x > 1e-3, "expected -dh/dx aligned with nx, got {dot_x}");
    assert!(dot_y_dx > 1e-3, "expected DirectX -dh/dy aligned with ny, got {dot_y_dx}");
}

#[test]
fn normals_are_resolution_equivalent_for_same_physical_surface() {
    let span = 1.0;
    let amp = 0.015;
    let make = |size: usize| {
        let spacing = span / size as f32;
        let h = FloatImage::from_fn(size, size, |x, y| {
            let px = x as f32 * spacing;
            let py = y as f32 * spacing;
            amp * (std::f32::consts::TAU * px / span).sin()
                * (std::f32::consts::TAU * py / span).cos()
        });
        normal::normal_from_physical_height(&h, spacing, spacing)
    };
    let n64 = make(64);
    let n128 = make(128);
    let mut sum = 0.0;
    let mut max = 0.0;
    let mut count = 0.0;
    for y in 2..62 {
        for x in 2..62 {
            let a = decode_normal(n64.get(x, y));
            let b = decode_normal(n128.get(x * 2, y * 2));
            let angle = angle_deg(a, b);
            sum += angle;
            max = f32::max(max, angle);
            count += 1.0;
        }
    }
    assert!(sum / count <= 2.0);
    assert!(max <= 4.0);
}

#[test]
fn ao_is_flat_one_and_cavity_selective() {
    let flat = FloatImage::new(32, 32, 0.0);
    let flat_ao = ao::ao_from_physical_height(&flat, 0.01, 0.01, 0.08);
    assert_all_close(flat_ao.data(), 1.0, 1e-6);

    let pit = FloatImage::from_fn(32, 32, |x, y| {
        let dx = x as f32 - 16.0;
        let dy = y as f32 - 16.0;
        if (dx * dx + dy * dy).sqrt() < 4.0 {
            -0.03
        } else {
            0.0
        }
    });
    let pit_ao = ao::ao_from_physical_height(&pit, 0.01, 0.01, 0.08);
    assert!(pit_ao.get(16, 16) + 0.08 < pit_ao.get(4, 4));

    let ridge = FloatImage::from_fn(32, 32, |x, y| {
        if (x as isize - 16).abs() <= 2 && (y as isize - 16).abs() <= 2 {
            0.03
        } else {
            0.0
        }
    });
    let ridge_ao = ao::ao_from_physical_height(&ridge, 0.01, 0.01, 0.08);
    assert!(ridge_ao.get(16, 16) >= ridge_ao.get(4, 4) - 0.02);
}

#[test]
fn roughness_is_independent_from_macro_slope() {
    let prior = RoughnessPrior {
        baseline: 0.7,
        variation: 0.2,
    };
    let flat = FloatImage::new(64, 8, 0.0);
    let ramp = FloatImage::from_fn(64, 8, |x, _| {
        0.5 + 0.5 * (std::f32::consts::TAU * x as f32 / 64.0).sin()
    });
    let flat_r = roughness::roughness_from_microsurface(&flat, prior);
    let ramp_r = roughness::roughness_from_microsurface(&ramp, prior);
    assert!((mean(flat_r.data()) - mean(ramp_r.data())).abs() <= 0.015);
    assert!((mean(flat_r.data()) - prior.baseline).abs() <= 0.01);
}

#[test]
fn semantic_metallic_and_orm_are_exact() {
    let mask = FloatImage::from_fn(8, 8, |x, y| if (x + y) % 2 == 0 { 1.0 } else { 0.0 });
    let dielectric = textureportal_core::derive::metallic::metallic_from_semantics(
        8,
        8,
        MaterialSemantics::Dielectric,
        None,
    )
    .expect("dielectric");
    let conductor = textureportal_core::derive::metallic::metallic_from_semantics(
        8,
        8,
        MaterialSemantics::Conductor,
        None,
    )
    .expect("conductor");
    let mixed = textureportal_core::derive::metallic::metallic_from_semantics(
        8,
        8,
        MaterialSemantics::Mixed,
        Some(&mask),
    )
    .expect("mixed");
    assert_all_close(dielectric.data(), 0.0, 0.0);
    assert_all_close(conductor.data(), 1.0, 0.0);
    assert_eq!(mixed.data(), mask.data());

    let ao = FloatImage::new(8, 8, 0.75);
    let roughness = FloatImage::new(8, 8, 0.6);
    let orm = pack_orm(&ao, &roughness, &mixed).expect("orm");
    for y in 0..8 {
        for x in 0..8 {
            assert_eq!(
                orm.get(x, y),
                [ao.get(x, y), roughness.get(x, y), mixed.get(x, y)]
            );
        }
    }
}

#[test]
fn source_fixtures_do_not_turn_pigment_or_illumination_into_geometry() {
    let lit_gradient = RgbImage::from_fn(256, 128, |x, _| {
        let v = 0.25 + x as f32 / 255.0 * 0.5;
        [v, v, v]
    });
    let lit_intent = SurfaceIntent {
        source_mode: SourceMode::LitCapture,
        ..Default::default()
    };
    let lit = derive_maps_from_base(&lit_gradient, &lit_intent).expect("lit");
    assert!(
        lit.quality.normal.mean_tilt_deg < 1.5,
        "lit capture mean tilt {}",
        lit.quality.normal.mean_tilt_deg
    );

    let chroma = RgbImage::from_fn(256, 128, |x, _| {
        if x < 128 {
            [0.2, 0.5, 0.2]
        } else {
            [0.5, 0.3805, 0.5]
        }
    });
    let chroma_out = derive_maps_from_base(&chroma, &SurfaceIntent::default()).expect("chroma");
    assert!(
        chroma_out.quality.normal.mean_tilt_deg < 2.0,
        "chroma edge mean tilt {}",
        chroma_out.quality.normal.mean_tilt_deg
    );
}

#[test]
fn near_uniform_noise_stays_material_baseline() {
    let base = RgbImage::from_fn(256, 256, |x, y| {
        let noise = (((x * 17 + y * 31) % 11) as f32 - 5.0) * 0.0001;
        [0.45 + noise, 0.4 + noise, 0.34 + noise]
    });
    let out = derive_maps_from_base(&base, &SurfaceIntent::default()).expect("derive");
    assert!(out.quality.normal.mean_tilt_deg < 1.0);
    assert!((mean(out.roughness.data()) - 0.65).abs() <= 0.01);
}

#[test]
fn opposite_polarity_inverts_height_direction() {
    let base = RgbImage::from_fn(128, 128, |x, _| {
        let v = 0.5 + 0.25 * (std::f32::consts::TAU * x as f32 / 128.0).sin();
        [v, v, v]
    });
    let mut light = profile_defaults(MaterialProfileId::MatteGround);
    light.structure_polarity = StructurePolarity::LightIsHigh;
    let mut dark = profile_defaults(MaterialProfileId::DryBark);
    dark.structure_polarity = StructurePolarity::DarkIsHigh;
    let light_out = derive_maps_from_base(&base, &light).expect("light high");
    let dark_out = derive_maps_from_base(&base, &dark).expect("dark high");
    let light_delta = light_out.height.get(32, 64) - light_out.height.get(96, 64);
    let dark_delta = dark_out.height.get(32, 64) - dark_out.height.get(96, 64);
    assert!(light_delta > 0.05, "light_delta={light_delta}");
    assert!(dark_delta < -0.05, "dark_delta={dark_delta}");
}

#[test]
fn determinism_wrapped_seams_and_backend_parity_hold() {
    let base = RgbImage::from_fn(48, 48, |x, y| {
        let v = ((x * 17 + y * 31) % 97) as f32 / 96.0;
        [v, 0.8 - v * 0.2, 0.25 + v * 0.3]
    });
    let mut cpu_intent = SurfaceIntent::default();
    cpu_intent.compute_backend = ComputeBackend::Cpu;
    let mut gpu_intent = cpu_intent.clone();
    gpu_intent.compute_backend = ComputeBackend::Gpu;
    let a = derive_maps_from_base(&base, &cpu_intent).expect("cpu a");
    let b = derive_maps_from_base(&base, &cpu_intent).expect("cpu b");
    let g = derive_maps_from_base(&base, &gpu_intent).expect("gpu request");
    assert_eq!(a.normal.data(), b.normal.data());
    assert_eq!(a.orm.data(), b.orm.data());
    assert_eq!(a.normal.data(), g.normal.data());
    assert_eq!(a.orm.data(), g.orm.data());
    assert!(
        !g.effective_intent.gpu_accelerated_ops.is_empty() || g.effective_intent.gpu_fallback,
        "GPU intent must execute GPU filters or explicitly report fallback"
    );
    if g.effective_intent.gpu_fallback {
        assert!(!g.effective_intent.cpu_fallback_ops.is_empty());
        assert!(g.effective_intent.warnings.iter().any(|warning| {
            warning == "gpu_requested_reference_cpu_fallback"
                || warning == "gpu_requested_partial_cpu_fallback"
        }));
    }

    let seam = FloatImage::from_fn(64, 16, |x, _| {
        (std::f32::consts::TAU * x as f32 / 64.0).sin() * 0.01
    });
    let normals = normal::normal_from_physical_height(&seam, 1.0 / 64.0, 1.0 / 16.0);
    let left = decode_normal(normals.get(0, 8));
    let right = decode_normal(normals.get(63, 8));
    assert!(angle_deg(left, right) < 4.0);
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len().max(1) as f32
}
