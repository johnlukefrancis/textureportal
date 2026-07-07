// Path: crates/textureportal_core/src/analysis/tileability/continuity.rs
// Description: Continuity metric for tile seams.

use crate::core::image::RgbImage;

use super::score_from_error;
use super::utils::mean_abs_rgb;

#[derive(Clone, Copy, Debug)]
pub struct ContinuityMetrics {
    pub error_lr: f32,
    pub error_tb: f32,
    pub score_lr: f32,
    pub score_tb: f32,
    pub continuity_score_percent: f32,
    pub sample_count: usize,
}

pub fn analyze_continuity(
    image: &RgbImage,
    stripe_width: usize,
    score_k: f32,
) -> ContinuityMetrics {
    let width = image.width();
    let height = image.height();
    if stripe_width == 0 || width == 0 || height == 0 {
        return ContinuityMetrics {
            error_lr: 0.0,
            error_tb: 0.0,
            score_lr: 100.0,
            score_tb: 100.0,
            continuity_score_percent: 100.0,
            sample_count: 0,
        };
    }

    let continuity_stripes = continuity_stripes_for(width, height, stripe_width);
    if continuity_stripes.is_empty() {
        return ContinuityMetrics {
            error_lr: 0.0,
            error_tb: 0.0,
            score_lr: 100.0,
            score_tb: 100.0,
            continuity_score_percent: 100.0,
            sample_count: 0,
        };
    }

    let mut worst_continuity = analyze_continuity_for_stripe(image, continuity_stripes[0], score_k);
    for stripe in continuity_stripes.iter().skip(1) {
        let candidate = analyze_continuity_for_stripe(image, *stripe, score_k);
        if candidate.continuity_score_percent < worst_continuity.continuity_score_percent {
            worst_continuity = candidate;
        }
    }
    worst_continuity
}

fn analyze_continuity_for_stripe(
    image: &RgbImage,
    stripe_width: usize,
    score_k: f32,
) -> ContinuityMetrics {
    let (error_lr, count_lr) = continuity_error_lr(image, stripe_width);
    let (error_tb, count_tb) = continuity_error_tb(image, stripe_width);

    let score_lr = score_from_error(error_lr, score_k);
    let score_tb = score_from_error(error_tb, score_k);
    let continuity_score_percent = (score_lr * score_tb).sqrt();
    let sample_count = count_lr + count_tb;

    ContinuityMetrics {
        error_lr,
        error_tb,
        score_lr,
        score_tb,
        continuity_score_percent,
        sample_count,
    }
}

fn continuity_stripes_for(width: usize, height: usize, base_stripe_width: usize) -> Vec<usize> {
    let max_stripe = (width / 2).min(height / 2);
    if max_stripe == 0 {
        return Vec::new();
    }

    vec![base_stripe_width.clamp(1, max_stripe)]
}

fn continuity_error_lr(image: &RgbImage, stripe_width: usize) -> (f32, usize) {
    let width = image.width();
    let height = image.height();
    if stripe_width == 0 || width < stripe_width || height == 0 {
        return (0.0, 0);
    }
    let mut sum = 0.0;
    let mut count = 0;
    let right_start = width.saturating_sub(stripe_width);
    for y in 0..height {
        for x in 0..stripe_width.min(width) {
            let left = image.get(x, y);
            let right = image.get(right_start + x, y);
            sum += mean_abs_rgb(left, right);
            count += 1;
        }
    }
    if count == 0 {
        return (0.0, 0);
    }
    (sum / count as f32, count)
}

fn continuity_error_tb(image: &RgbImage, stripe_width: usize) -> (f32, usize) {
    let width = image.width();
    let height = image.height();
    if stripe_width == 0 || height < stripe_width || width == 0 {
        return (0.0, 0);
    }
    let mut sum = 0.0;
    let mut count = 0;
    let bottom_start = height.saturating_sub(stripe_width);
    for y in 0..stripe_width.min(height) {
        for x in 0..width {
            let top = image.get(x, y);
            let bottom = image.get(x, bottom_start + y);
            sum += mean_abs_rgb(top, bottom);
            count += 1;
        }
    }
    if count == 0 {
        return (0.0, 0);
    }
    (sum / count as f32, count)
}
