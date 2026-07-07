// Path: crates/textureportal_core/src/analysis/tileability/frame.rs
// Description: Frame/rim metric for border-vs-interior divergence across multiple stripe scales.

use crate::core::image::RgbImage;

use super::score_from_error;
use super::utils::mean_abs_rgb;

#[derive(Clone, Copy, Debug)]
pub struct FrameMetrics {
    pub frame_score_percent: f32,
    pub frame_error_lr: f32,
    pub frame_error_tb: f32,
    pub sample_count: usize,
}

pub fn analyze_frame(image: &RgbImage, stripe_width: usize, score_k: f32) -> FrameMetrics {
    let width = image.width();
    let height = image.height();
    if stripe_width == 0 || width == 0 || height == 0 {
        return FrameMetrics {
            frame_score_percent: 100.0,
            frame_error_lr: 0.0,
            frame_error_tb: 0.0,
            sample_count: 0,
        };
    }

    let frame_stripes = frame_stripes_for(width, height, stripe_width);
    if frame_stripes.is_empty() {
        return FrameMetrics {
            frame_score_percent: 100.0,
            frame_error_lr: 0.0,
            frame_error_tb: 0.0,
            sample_count: 0,
        };
    }

    let mut worst = analyze_frame_for_stripe(image, frame_stripes[0], score_k);
    for stripe in frame_stripes.iter().skip(1) {
        let candidate = analyze_frame_for_stripe(image, *stripe, score_k);
        worst.sample_count += candidate.sample_count;
        if candidate.frame_score_percent < worst.frame_score_percent {
            worst.frame_score_percent = candidate.frame_score_percent;
            worst.frame_error_lr = candidate.frame_error_lr;
            worst.frame_error_tb = candidate.frame_error_tb;
        }
    }
    worst
}

fn analyze_frame_for_stripe(image: &RgbImage, stripe_width: usize, score_k: f32) -> FrameMetrics {
    let width = image.width();
    let height = image.height();
    if stripe_width == 0 || width < stripe_width * 3 || height < stripe_width * 3 {
        return FrameMetrics {
            frame_score_percent: 100.0,
            frame_error_lr: 0.0,
            frame_error_tb: 0.0,
            sample_count: 0,
        };
    }

    let (left_delta, left_pair_count) =
        mean_abs_rgb_strip_delta_x(image, 0, stripe_width, stripe_width, 0, height);
    let (right_delta, right_pair_count) = mean_abs_rgb_strip_delta_x(
        image,
        width - stripe_width,
        width - stripe_width * 2,
        stripe_width,
        0,
        height,
    );
    let (top_delta, top_pair_count) =
        mean_abs_rgb_strip_delta_y(image, 0, stripe_width, stripe_width, 0, width);
    let (bottom_delta, bottom_pair_count) = mean_abs_rgb_strip_delta_y(
        image,
        height - stripe_width,
        height - stripe_width * 2,
        stripe_width,
        0,
        width,
    );

    let left_excess = frame_excess(
        left_delta,
        reference_strip_delta_x(image, stripe_width, true),
    );
    let right_excess = frame_excess(
        right_delta,
        reference_strip_delta_x(image, stripe_width, false),
    );
    let top_excess = frame_excess(
        top_delta,
        reference_strip_delta_y(image, stripe_width, true),
    );
    let bottom_excess = frame_excess(
        bottom_delta,
        reference_strip_delta_y(image, stripe_width, false),
    );

    let frame_error_lr = left_excess.max(right_excess);
    let frame_error_tb = top_excess.max(bottom_excess);
    let frame_error = frame_error_lr.max(frame_error_tb);

    FrameMetrics {
        frame_score_percent: score_from_error(frame_error, score_k),
        frame_error_lr,
        frame_error_tb,
        sample_count: left_pair_count + right_pair_count + top_pair_count + bottom_pair_count,
    }
}

fn frame_excess(border_delta: f32, reference_delta: Option<f32>) -> f32 {
    const SMOOTHNESS_MARGIN: f32 = 0.12;
    const REFERENCE_ALLOWANCE: f32 = 1.35;

    let allowed = reference_delta.unwrap_or(0.0) * REFERENCE_ALLOWANCE + SMOOTHNESS_MARGIN;
    (border_delta - allowed).max(0.0)
}

fn reference_strip_delta_x(image: &RgbImage, strip_width: usize, left_side: bool) -> Option<f32> {
    let width = image.width();
    let height = image.height();
    if strip_width == 0 || width < strip_width * 4 || height == 0 {
        return None;
    }
    let (first_x0, second_x0) = if left_side {
        (strip_width, strip_width * 2)
    } else {
        (width - strip_width * 2, width - strip_width * 3)
    };
    let (delta, count) =
        mean_abs_rgb_strip_delta_x(image, first_x0, second_x0, strip_width, 0, height);
    (count > 0).then_some(delta)
}

fn reference_strip_delta_y(image: &RgbImage, strip_height: usize, top_side: bool) -> Option<f32> {
    let width = image.width();
    let height = image.height();
    if strip_height == 0 || height < strip_height * 4 || width == 0 {
        return None;
    }
    let (first_y0, second_y0) = if top_side {
        (strip_height, strip_height * 2)
    } else {
        (height - strip_height * 2, height - strip_height * 3)
    };
    let (delta, count) =
        mean_abs_rgb_strip_delta_y(image, first_y0, second_y0, strip_height, 0, width);
    (count > 0).then_some(delta)
}

fn mean_abs_rgb_strip_delta_x(
    image: &RgbImage,
    border_x0: usize,
    inner_x0: usize,
    strip_width: usize,
    y0: usize,
    y1: usize,
) -> (f32, usize) {
    let width = image.width();
    let height = image.height();
    let y1 = y1.min(height);
    if strip_width == 0
        || border_x0 + strip_width > width
        || inner_x0 + strip_width > width
        || y0 >= y1
        || width == 0
        || height == 0
    {
        return (0.0, 0);
    }

    let mut sum = 0.0_f32;
    let mut count = 0_usize;
    for y in y0..y1 {
        for dx in 0..strip_width {
            let border_pixel = image.get(border_x0 + dx, y);
            let inner_pixel = image.get(inner_x0 + dx, y);
            sum += mean_abs_rgb(border_pixel, inner_pixel);
            count += 1;
        }
    }

    if count == 0 {
        return (0.0, 0);
    }

    (sum / count as f32, count)
}

fn mean_abs_rgb_strip_delta_y(
    image: &RgbImage,
    border_y0: usize,
    inner_y0: usize,
    strip_height: usize,
    x0: usize,
    x1: usize,
) -> (f32, usize) {
    let width = image.width();
    let height = image.height();
    let x1 = x1.min(width);
    if strip_height == 0
        || border_y0 + strip_height > height
        || inner_y0 + strip_height > height
        || x0 >= x1
        || width == 0
        || height == 0
    {
        return (0.0, 0);
    }

    let mut sum = 0.0_f32;
    let mut count = 0_usize;
    for dy in 0..strip_height {
        let border_y = border_y0 + dy;
        let inner_y = inner_y0 + dy;
        for x in x0..x1 {
            let border_pixel = image.get(x, border_y);
            let inner_pixel = image.get(x, inner_y);
            sum += mean_abs_rgb(border_pixel, inner_pixel);
            count += 1;
        }
    }

    if count == 0 {
        return (0.0, 0);
    }

    (sum / count as f32, count)
}

fn frame_stripes_for(width: usize, height: usize, base_stripe_width: usize) -> Vec<usize> {
    let max_stripe = (width / 4).min(height / 4);
    if max_stripe == 0 {
        return Vec::new();
    }

    let mut stripes = Vec::with_capacity(3);
    for scale in [2_usize, 4, 8] {
        let scaled = base_stripe_width.saturating_mul(scale);
        let clamped = scaled.clamp(1, max_stripe);
        if !stripes.contains(&clamped) {
            stripes.push(clamped);
        }
    }
    stripes
}
