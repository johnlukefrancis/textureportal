// Path: crates/textureportal_core/src/analysis/tileability.rs
// Description: Tileability analysis and report.

use serde::Serialize;

use crate::core::image::RgbImage;

mod band_hf;
mod continuity;
mod edge;
mod frame;
mod utils;

const EDGE_SCORE_K: f32 = 4.5;
const CONTINUITY_SCORE_K: f32 = 4.5;
const BAND_HF_SCORE_K: f32 = 2.2;
const BAND_HF_FLAT_THRESHOLD: f32 = 0.03;
const FRAME_SCORE_K: f32 = 5.0;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct TileabilityReport {
    pub score_percent: f32,
    pub edge_match_score_percent: f32,
    pub band_hf_similarity_score_percent: f32,
    pub continuity_score_percent: f32,
    pub frame_score_percent: f32,
    pub seamless_score_percent: f32,
    pub stripe_width: u32,
    pub sample_count: u32,
    pub score_lr: f32,
    pub score_tb: f32,
    pub error_lr: f32,
    pub error_tb: f32,
    pub color_lr: f32,
    pub color_tb: f32,
    pub gradient_lr: f32,
    pub gradient_tb: f32,
    pub band_hf_edge_energy_lr: f32,
    pub band_hf_edge_energy_tb: f32,
    pub band_hf_inner_energy_lr: f32,
    pub band_hf_inner_energy_tb: f32,
    pub band_hf_similarity_lr: f32,
    pub band_hf_similarity_tb: f32,
    pub band_hf_similarity_error_lr: f32,
    pub band_hf_similarity_error_tb: f32,
    pub continuity_score_lr: f32,
    pub continuity_score_tb: f32,
    pub continuity_error_lr: f32,
    pub continuity_error_tb: f32,
    pub frame_error_lr: f32,
    pub frame_error_tb: f32,
}

pub fn analyze_tileability(image: &RgbImage) -> TileabilityReport {
    let width = image.width();
    let height = image.height();
    if width == 0 || height == 0 {
        return TileabilityReport {
            score_percent: 0.0,
            edge_match_score_percent: 0.0,
            band_hf_similarity_score_percent: 0.0,
            continuity_score_percent: 0.0,
            frame_score_percent: 0.0,
            seamless_score_percent: 0.0,
            stripe_width: 0,
            sample_count: 0,
            score_lr: 0.0,
            score_tb: 0.0,
            error_lr: 0.0,
            error_tb: 0.0,
            color_lr: 0.0,
            color_tb: 0.0,
            gradient_lr: 0.0,
            gradient_tb: 0.0,
            band_hf_edge_energy_lr: 0.0,
            band_hf_edge_energy_tb: 0.0,
            band_hf_inner_energy_lr: 0.0,
            band_hf_inner_energy_tb: 0.0,
            band_hf_similarity_lr: 0.0,
            band_hf_similarity_tb: 0.0,
            band_hf_similarity_error_lr: 0.0,
            band_hf_similarity_error_tb: 0.0,
            continuity_score_lr: 0.0,
            continuity_score_tb: 0.0,
            continuity_error_lr: 0.0,
            continuity_error_tb: 0.0,
            frame_error_lr: 0.0,
            frame_error_tb: 0.0,
        };
    }

    let stripe_width = stripe_width_for(image);
    let edge = edge::analyze_edge_mismatch(image, EDGE_SCORE_K);
    let band_hf =
        band_hf::analyze_band_hf(image, stripe_width, BAND_HF_SCORE_K, BAND_HF_FLAT_THRESHOLD);
    let continuity = continuity::analyze_continuity(image, stripe_width, CONTINUITY_SCORE_K);
    let frame = frame::analyze_frame(image, stripe_width, FRAME_SCORE_K);

    let seamless_score_percent = geometric_mean(&[
        edge.edge_match_score_percent,
        band_hf.similarity_score_percent,
        continuity.continuity_score_percent,
        frame.frame_score_percent,
    ]);
    let score_percent = seamless_score_percent.min(continuity.continuity_score_percent);

    let sample_count = band_hf.sample_count + continuity.sample_count + frame.sample_count;

    TileabilityReport {
        score_percent,
        edge_match_score_percent: edge.edge_match_score_percent,
        band_hf_similarity_score_percent: band_hf.similarity_score_percent,
        continuity_score_percent: continuity.continuity_score_percent,
        frame_score_percent: frame.frame_score_percent,
        seamless_score_percent,
        stripe_width: stripe_width as u32,
        sample_count: sample_count as u32,
        score_lr: edge.score_lr,
        score_tb: edge.score_tb,
        error_lr: edge.error_lr,
        error_tb: edge.error_tb,
        color_lr: edge.color_lr,
        color_tb: edge.color_tb,
        gradient_lr: edge.gradient_lr,
        gradient_tb: edge.gradient_tb,
        band_hf_edge_energy_lr: band_hf.edge_energy_lr,
        band_hf_edge_energy_tb: band_hf.edge_energy_tb,
        band_hf_inner_energy_lr: band_hf.inner_energy_lr,
        band_hf_inner_energy_tb: band_hf.inner_energy_tb,
        band_hf_similarity_lr: band_hf.similarity_score_lr,
        band_hf_similarity_tb: band_hf.similarity_score_tb,
        band_hf_similarity_error_lr: band_hf.similarity_error_lr,
        band_hf_similarity_error_tb: band_hf.similarity_error_tb,
        continuity_score_lr: continuity.score_lr,
        continuity_score_tb: continuity.score_tb,
        continuity_error_lr: continuity.error_lr,
        continuity_error_tb: continuity.error_tb,
        frame_error_lr: frame.frame_error_lr,
        frame_error_tb: frame.frame_error_tb,
    }
}

fn stripe_width_for(image: &RgbImage) -> usize {
    let width = image.width();
    let height = image.height();
    if width == 0 || height == 0 {
        return 0;
    }
    let min_dim = width.min(height).max(1);
    let base = (min_dim / 64).clamp(4, 32);
    base.min(width / 2).min(height / 2)
}

pub(super) fn score_from_error(error: f32, score_k: f32) -> f32 {
    let value = 100.0 * (-score_k * error.max(0.0)).exp();
    value.clamp(0.0, 100.0)
}

fn geometric_mean(values: &[f32]) -> f32 {
    if values.is_empty() || values.iter().any(|value| !value.is_finite()) {
        return 0.0;
    }
    let mut product = 1.0;
    for value in values {
        product *= value.max(0.0);
    }
    product.powf(1.0 / values.len() as f32)
}

#[cfg(test)]
#[path = "tileability_tests.rs"]
mod tests;
