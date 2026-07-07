// Path: crates/textureportal_core/tests/source_fidelity_fixtures.rs
// Description: Source interpretation and lit-capture fidelity fixtures.

use textureportal_core::core::image::RgbImage;
use textureportal_core::pipeline::pipeline::derive_maps_from_base;
use textureportal_core::{SourceMode, SurfaceIntent};

#[test]
fn lit_capture_preserves_grayscale_and_chromatic_material_detail() {
    let lit_material = RgbImage::from_fn(160, 96, |x, y| {
        let illumination = 0.72 + 0.22 * (std::f32::consts::TAU * x as f32 / 160.0).sin();
        let gray_detail = if (x / 8) % 2 == 0 { 0.34 } else { 0.54 };
        let chroma = if y < 48 {
            [1.0, 0.82, 0.72]
        } else {
            [0.72, 0.9, 1.0]
        };
        [
            (gray_detail * chroma[0] * illumination).clamp(0.0, 1.0),
            (gray_detail * chroma[1] * illumination).clamp(0.0, 1.0),
            (gray_detail * chroma[2] * illumination).clamp(0.0, 1.0),
        ]
    });
    let intent = SurfaceIntent {
        source_mode: SourceMode::LitCapture,
        ..Default::default()
    };
    let out = derive_maps_from_base(&lit_material, &intent).expect("lit detail");

    let bright_stripe = luma(out.base_color.get(12, 24));
    let dark_stripe = luma(out.base_color.get(20, 24));
    assert!(
        (bright_stripe - dark_stripe).abs() > 0.08,
        "lit capture removed grayscale material detail"
    );
    let warm = out.base_color.get(40, 20);
    let cool = out.base_color.get(40, 72);
    assert!(
        (warm[0] - cool[0]).abs() > 0.04 && (warm[2] - cool[2]).abs() > 0.04,
        "lit capture removed chromatic material detail"
    );
}

#[test]
fn lit_capture_highlights_report_failure_confidence() {
    let highlighted = RgbImage::from_fn(96, 96, |x, y| {
        if (28..68).contains(&x) && (28..68).contains(&y) {
            [1.0, 0.98, 0.94]
        } else {
            [0.42, 0.36, 0.3]
        }
    });
    let intent = SurfaceIntent {
        source_mode: SourceMode::LitCapture,
        ..Default::default()
    };
    let out = derive_maps_from_base(&highlighted, &intent).expect("lit highlights");
    assert!(out.effective_intent.source_confidence < 0.75);
    assert!(out
        .effective_intent
        .warnings
        .iter()
        .any(|warning| { warning == "highlight_pixels_make_lit_capture_separation_less_certain" }));
}

fn luma(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}
