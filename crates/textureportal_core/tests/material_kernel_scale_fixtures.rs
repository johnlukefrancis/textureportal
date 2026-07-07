// Path: crates/textureportal_core/tests/material_kernel_scale_fixtures.rs
// Description: Material-profiled PBR physical scale regression fixtures.

use textureportal_core::core::image::{FloatImage, RgbImage};
use textureportal_core::derive::ao;
use textureportal_core::pipeline::pipeline::{derive_maps_from_base, DerivedMaps};
use textureportal_core::{ComputeBackend, SurfaceIntent};

fn decode_normal(rgb: [f32; 3]) -> [f32; 3] {
    [rgb[0] * 2.0 - 1.0, rgb[1] * 2.0 - 1.0, rgb[2] * 2.0 - 1.0]
}

fn angle_deg(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    dot.acos().to_degrees()
}

#[test]
fn ao_physical_scale_is_equivalent_at_1k_2k_4k() {
    let span = 1.2;
    let ao_distance_m = 0.055;
    let make_ao = |size: usize| {
        let spacing = span / size as f32;
        let height = FloatImage::from_fn(size, size, |x, y| {
            let px = x as f32 / size as f32 - 0.5;
            let py = y as f32 / size as f32 - 0.5;
            let r = (px * px + py * py).sqrt();
            -0.03 * (-(r / 0.08).powi(2)).exp()
        });
        ao::ao_from_physical_height(&height, spacing, spacing, ao_distance_m)
    };
    let ao_1k = make_ao(1024);
    let ao_2k = make_ao(2048);
    let ao_4k = make_ao(4096);
    assert_downsampled_ao_matches(&ao_1k, &ao_2k, 2, 0.015);
    assert_downsampled_ao_matches(&ao_1k, &ao_4k, 4, 0.015);
}

#[test]
#[ignore = "manual 1K/2K/4K full-pipeline evidence lane; too heavy for default debug test runs"]
fn complete_pipeline_height_normal_ao_equivalence_1k_2k_4k() {
    let make_output = |size: usize| {
        let base = RgbImage::from_fn(size, size, |x, y| {
            let px = x as f32 / size as f32;
            let py = y as f32 / size as f32;
            let wave = 0.5
                + 0.18 * (std::f32::consts::TAU * px).sin()
                + 0.08 * (std::f32::consts::TAU * py * 3.0).cos();
            [wave, wave * 0.92, wave * 0.78]
        });
        let intent = SurfaceIntent {
            compute_backend: ComputeBackend::Cpu,
            ..Default::default()
        };
        derive_maps_from_base(&base, &intent).expect("derive scale output")
    };

    let out_1k = make_output(1024);
    let out_2k = make_output(2048);
    assert_pipeline_maps_match_at_scale(&out_1k, &out_2k, 2);
    let out_4k = make_output(4096);
    assert_pipeline_maps_match_at_scale(&out_1k, &out_4k, 4);
}

fn assert_downsampled_ao_matches(
    reference: &FloatImage,
    candidate: &FloatImage,
    scale: usize,
    tolerance: f32,
) {
    for y in (0..reference.height()).step_by(16) {
        for x in (0..reference.width()).step_by(16) {
            let value = candidate.get(x * scale, y * scale);
            assert!(
                (reference.get(x, y) - value).abs() <= tolerance,
                "AO mismatch at {x},{y}: {} vs {value}",
                reference.get(x, y)
            );
        }
    }
}

fn assert_pipeline_maps_match_at_scale(
    reference: &DerivedMaps,
    candidate: &DerivedMaps,
    scale: usize,
) {
    for y in (0..reference.height.height()).step_by(32) {
        for x in (0..reference.height.width()).step_by(32) {
            let sx = x * scale;
            let sy = y * scale;
            assert!((reference.height.get(x, y) - candidate.height.get(sx, sy)).abs() <= 0.035);
            assert!((reference.ao.get(x, y) - candidate.ao.get(sx, sy)).abs() <= 0.035);
            let a = decode_normal(reference.normal.get(x, y));
            let b = decode_normal(candidate.normal.get(sx, sy));
            assert!(angle_deg(a, b) <= 6.0);
        }
    }
}
