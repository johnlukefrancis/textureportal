// Path: crates/textureportal_core/examples/material_fidelity_evidence/cases.rs
// Description: Procedural cases for TexturePortal material-fidelity evidence.

use textureportal_core::core::image::RgbImage;
use textureportal_core::{
    profile_defaults, ComputeBackend, MaterialProfileId, SourceMode, StructurePolarity,
    SurfaceIntent,
};

pub struct Case {
    pub id: &'static str,
    pub image: RgbImage,
    pub intent: SurfaceIntent,
}

pub fn corpus_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for profile in [
        MaterialProfileId::UnclassifiedGeneric,
        MaterialProfileId::DryBark,
        MaterialProfileId::DryWood,
        MaterialProfileId::MatteStone,
        MaterialProfileId::MatteGround,
        MaterialProfileId::SatinPlastic,
        MaterialProfileId::CleanMetal,
    ] {
        cases.push(Case {
            id: profile_key(profile),
            image: RgbImage::new(256, 256, [0.44, 0.38, 0.32]),
            intent: intent_for(profile, SourceMode::Albedo, StructurePolarity::LightIsHigh),
        });
    }
    cases.extend([
        Case {
            id: "lit_low_frequency_grayscale_detail",
            image: lit_detail(256),
            intent: intent_for(
                MaterialProfileId::DryWood,
                SourceMode::LitCapture,
                StructurePolarity::LightIsHigh,
            ),
        },
        Case {
            id: "pigment_edge_not_relief",
            image: pigment_edge(256, 192),
            intent: intent_for(
                MaterialProfileId::MatteStone,
                SourceMode::Albedo,
                StructurePolarity::LightIsHigh,
            ),
        },
        Case {
            id: "highlight_low_confidence",
            image: highlight(256),
            intent: intent_for(
                MaterialProfileId::SatinPlastic,
                SourceMode::LitCapture,
                StructurePolarity::LightIsHigh,
            ),
        },
        Case {
            id: "noise_conservative_prior",
            image: noise(256),
            intent: intent_for(
                MaterialProfileId::DryBark,
                SourceMode::Albedo,
                StructurePolarity::DarkIsHigh,
            ),
        },
        Case {
            id: "polarity_light_high",
            image: sinusoidal_albedo(256),
            intent: intent_for(
                MaterialProfileId::MatteGround,
                SourceMode::Albedo,
                StructurePolarity::LightIsHigh,
            ),
        },
        Case {
            id: "polarity_dark_high",
            image: sinusoidal_albedo(256),
            intent: intent_for(
                MaterialProfileId::DryBark,
                SourceMode::Albedo,
                StructurePolarity::DarkIsHigh,
            ),
        },
    ]);
    cases
}

pub fn intent_for(
    profile: MaterialProfileId,
    source_mode: SourceMode,
    polarity: StructurePolarity,
) -> SurfaceIntent {
    let mut intent = profile_defaults(profile);
    intent.source_mode = source_mode;
    intent.structure_polarity = polarity;
    intent.compute_backend = ComputeBackend::Cpu;
    intent
}

fn profile_key(profile: MaterialProfileId) -> &'static str {
    match profile {
        MaterialProfileId::UnclassifiedGeneric => "profile_flat_unclassified_generic",
        MaterialProfileId::DryBark => "profile_flat_dry_bark",
        MaterialProfileId::DryWood => "profile_flat_dry_wood",
        MaterialProfileId::MatteStone => "profile_flat_matte_stone",
        MaterialProfileId::MatteGround => "profile_flat_matte_ground",
        MaterialProfileId::SatinPlastic => "profile_flat_satin_plastic",
        MaterialProfileId::CleanMetal => "profile_flat_clean_metal",
    }
}

fn sinusoidal_albedo(size: usize) -> RgbImage {
    RgbImage::from_fn(size, size, |x, _| {
        let v = 0.5 + 0.25 * (std::f32::consts::TAU * x as f32 / size as f32).sin();
        [v, v, v]
    })
}

fn pigment_edge(width: usize, height: usize) -> RgbImage {
    RgbImage::from_fn(width, height, |x, _| {
        if x < width / 2 {
            [0.2, 0.5, 0.2]
        } else {
            [0.5, 0.3805, 0.5]
        }
    })
}

fn lit_detail(size: usize) -> RgbImage {
    RgbImage::from_fn(size, size, |x, y| {
        let illumination = 0.72 + 0.22 * (std::f32::consts::TAU * x as f32 / size as f32).sin();
        let detail = if (x / 8) % 2 == 0 { 0.34 } else { 0.54 };
        let chroma = if y < size / 2 {
            [1.0, 0.82, 0.72]
        } else {
            [0.72, 0.9, 1.0]
        };
        [
            detail * chroma[0] * illumination,
            detail * chroma[1] * illumination,
            detail * chroma[2] * illumination,
        ]
    })
}

fn highlight(size: usize) -> RgbImage {
    RgbImage::from_fn(size, size, |x, y| {
        if x > size / 3 && x < size * 2 / 3 && y > size / 3 && y < size * 2 / 3 {
            [1.0, 0.98, 0.94]
        } else {
            [0.42, 0.36, 0.3]
        }
    })
}

fn noise(size: usize) -> RgbImage {
    RgbImage::from_fn(size, size, |x, y| {
        let value = 0.45 + deterministic_noise(x, y) * 0.045;
        [value, value, value]
    })
}

fn deterministic_noise(x: usize, y: usize) -> f32 {
    let mut value = (x as u32).wrapping_mul(747_796_405) ^ (y as u32).wrapping_mul(2_891_336_453);
    value = (value ^ (value >> 16)).wrapping_mul(2_246_822_519);
    let unit = (value ^ (value >> 13)) as f32 / u32::MAX as f32;
    unit * 2.0 - 1.0
}
