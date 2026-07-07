// Path: crates/textureportal_core/src/analysis/tileability/edge.rs
// Description: Edge matching metric for tile seams.

use crate::core::image::RgbImage;

use super::score_from_error;
use super::utils::mean_abs_rgb;

const COLOR_WEIGHT: f32 = 0.8;
const GRADIENT_WEIGHT: f32 = 0.2;

#[derive(Clone, Copy, Debug)]
pub struct EdgeMetrics {
    pub color_lr: f32,
    pub color_tb: f32,
    pub gradient_lr: f32,
    pub gradient_tb: f32,
    pub error_lr: f32,
    pub error_tb: f32,
    pub score_lr: f32,
    pub score_tb: f32,
    pub edge_match_score_percent: f32,
}

pub fn analyze_edge_mismatch(image: &RgbImage, score_k: f32) -> EdgeMetrics {
    let (color_lr, gradient_lr) = edge_error_lr(image);
    let (color_tb, gradient_tb) = edge_error_tb(image);
    let error_lr = COLOR_WEIGHT * color_lr + GRADIENT_WEIGHT * gradient_lr;
    let error_tb = COLOR_WEIGHT * color_tb + GRADIENT_WEIGHT * gradient_tb;
    let score_lr = score_from_error(error_lr, score_k);
    let score_tb = score_from_error(error_tb, score_k);
    let edge_match_score_percent = (score_lr * score_tb).sqrt();

    EdgeMetrics {
        color_lr,
        color_tb,
        gradient_lr,
        gradient_tb,
        error_lr,
        error_tb,
        score_lr,
        score_tb,
        edge_match_score_percent,
    }
}

fn edge_error_lr(image: &RgbImage) -> (f32, f32) {
    let width = image.width();
    let height = image.height();
    if width == 0 || height == 0 {
        return (0.0, 0.0);
    }
    let mut color_sum = 0.0;
    let mut grad_sum = 0.0;
    for y in 0..height {
        let left = image.get(0, y);
        let right = image.get(width - 1, y);
        color_sum += mean_abs_rgb(left, right);
        if width > 1 {
            let left_grad = sub_rgb(image.get(1, y), left);
            let right_grad = sub_rgb(right, image.get(width - 2, y));
            grad_sum += mean_abs_rgb(left_grad, right_grad);
        }
    }
    let color_mean = color_sum / height as f32;
    let grad_mean = if width > 1 {
        grad_sum / height as f32
    } else {
        0.0
    };
    (color_mean, grad_mean)
}

fn edge_error_tb(image: &RgbImage) -> (f32, f32) {
    let width = image.width();
    let height = image.height();
    if width == 0 || height == 0 {
        return (0.0, 0.0);
    }
    let mut color_sum = 0.0;
    let mut grad_sum = 0.0;
    for x in 0..width {
        let top = image.get(x, 0);
        let bottom = image.get(x, height - 1);
        color_sum += mean_abs_rgb(top, bottom);
        if height > 1 {
            let top_grad = sub_rgb(image.get(x, 1), top);
            let bottom_grad = sub_rgb(bottom, image.get(x, height - 2));
            grad_sum += mean_abs_rgb(top_grad, bottom_grad);
        }
    }
    let color_mean = color_sum / width as f32;
    let grad_mean = if height > 1 {
        grad_sum / width as f32
    } else {
        0.0
    };
    (color_mean, grad_mean)
}

fn sub_rgb(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
