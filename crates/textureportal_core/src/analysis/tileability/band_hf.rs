// Path: crates/textureportal_core/src/analysis/tileability/band_hf.rs
// Description: Band high-frequency similarity metric.

use crate::core::image::RgbImage;

use super::score_from_error;
use super::utils::luminance;

const LOG_EPS: f32 = 1e-6;

#[derive(Clone, Copy, Debug)]
pub struct BandHfMetrics {
    pub edge_energy_lr: f32,
    pub edge_energy_tb: f32,
    pub inner_energy_lr: f32,
    pub inner_energy_tb: f32,
    pub similarity_error_lr: f32,
    pub similarity_error_tb: f32,
    pub similarity_score_lr: f32,
    pub similarity_score_tb: f32,
    pub similarity_score_percent: f32,
    pub sample_count: usize,
}

pub fn analyze_band_hf(
    image: &RgbImage,
    stripe_width: usize,
    score_k: f32,
    flat_threshold: f32,
) -> BandHfMetrics {
    let width = image.width();
    let height = image.height();
    if stripe_width == 0 || width == 0 || height == 0 {
        return BandHfMetrics {
            edge_energy_lr: 0.0,
            edge_energy_tb: 0.0,
            inner_energy_lr: 0.0,
            inner_energy_tb: 0.0,
            similarity_error_lr: 0.0,
            similarity_error_tb: 0.0,
            similarity_score_lr: 100.0,
            similarity_score_tb: 100.0,
            similarity_score_percent: 100.0,
            sample_count: 0,
        };
    }

    let (edge_energy_lr, inner_energy_lr, count_lr) = band_energy_lr(image, stripe_width);
    let (edge_energy_tb, inner_energy_tb, count_tb) = band_energy_tb(image, stripe_width);

    let (similarity_score_lr, similarity_error_lr) =
        similarity_score(edge_energy_lr, inner_energy_lr, score_k, flat_threshold);
    let (similarity_score_tb, similarity_error_tb) =
        similarity_score(edge_energy_tb, inner_energy_tb, score_k, flat_threshold);

    let similarity_score_percent = (similarity_score_lr * similarity_score_tb).sqrt();
    let sample_count = count_lr + count_tb;

    BandHfMetrics {
        edge_energy_lr,
        edge_energy_tb,
        inner_energy_lr,
        inner_energy_tb,
        similarity_error_lr,
        similarity_error_tb,
        similarity_score_lr,
        similarity_score_tb,
        similarity_score_percent,
        sample_count,
    }
}

fn band_energy_lr(image: &RgbImage, stripe_width: usize) -> (f32, f32, usize) {
    let width = image.width();
    let height = image.height();
    if stripe_width == 0 || width < stripe_width * 2 || height == 0 {
        return (0.0, 0.0, 0);
    }

    let (left_edge_sum, left_edge_count) = hf_energy_region(image, 0, stripe_width, 0, height);
    let (left_inner_sum, left_inner_count) =
        hf_energy_region(image, stripe_width, stripe_width * 2, 0, height);
    let (right_edge_sum, right_edge_count) =
        hf_energy_region(image, width - stripe_width, width, 0, height);
    let (right_inner_sum, right_inner_count) = hf_energy_region(
        image,
        width - stripe_width * 2,
        width - stripe_width,
        0,
        height,
    );

    let edge_sum = left_edge_sum + right_edge_sum;
    let edge_count = left_edge_count + right_edge_count;
    let inner_sum = left_inner_sum + right_inner_sum;
    let inner_count = left_inner_count + right_inner_count;

    let edge_energy = mean_from_sum(edge_sum, edge_count);
    let inner_energy = mean_from_sum(inner_sum, inner_count);
    let sample_count = edge_count + inner_count;

    (edge_energy, inner_energy, sample_count)
}

fn band_energy_tb(image: &RgbImage, stripe_width: usize) -> (f32, f32, usize) {
    let width = image.width();
    let height = image.height();
    if stripe_width == 0 || height < stripe_width * 2 || width == 0 {
        return (0.0, 0.0, 0);
    }

    let (top_edge_sum, top_edge_count) = hf_energy_region(image, 0, width, 0, stripe_width);
    let (top_inner_sum, top_inner_count) =
        hf_energy_region(image, 0, width, stripe_width, stripe_width * 2);
    let (bottom_edge_sum, bottom_edge_count) =
        hf_energy_region(image, 0, width, height - stripe_width, height);
    let (bottom_inner_sum, bottom_inner_count) = hf_energy_region(
        image,
        0,
        width,
        height - stripe_width * 2,
        height - stripe_width,
    );

    let edge_sum = top_edge_sum + bottom_edge_sum;
    let edge_count = top_edge_count + bottom_edge_count;
    let inner_sum = top_inner_sum + bottom_inner_sum;
    let inner_count = top_inner_count + bottom_inner_count;

    let edge_energy = mean_from_sum(edge_sum, edge_count);
    let inner_energy = mean_from_sum(inner_sum, inner_count);
    let sample_count = edge_count + inner_count;

    (edge_energy, inner_energy, sample_count)
}

fn hf_energy_region(image: &RgbImage, x0: usize, x1: usize, y0: usize, y1: usize) -> (f32, usize) {
    let width = image.width();
    let height = image.height();
    let x1 = x1.min(width);
    let y1 = y1.min(height);
    if x0 >= x1 || y0 >= y1 || width == 0 || height == 0 {
        return (0.0, 0);
    }

    let mut sum = 0.0;
    let mut count = 0;
    for y in y0..y1 {
        let y_next = if y + 1 < height { y + 1 } else { y };
        for x in x0..x1 {
            let x_next = if x + 1 < width { x + 1 } else { x };
            let lum = luminance(image.get(x, y));
            let lum_x = luminance(image.get(x_next, y));
            let lum_y = luminance(image.get(x, y_next));
            let dx = lum_x - lum;
            let dy = lum_y - lum;
            let energy = (dx.abs() + dy.abs()) * 0.5;
            sum += energy;
            count += 1;
        }
    }

    (sum, count)
}

fn similarity_score(
    edge_energy: f32,
    inner_energy: f32,
    score_k: f32,
    flat_threshold: f32,
) -> (f32, f32) {
    if edge_energy < flat_threshold && inner_energy < flat_threshold {
        let ratio = (edge_energy + LOG_EPS) / (inner_energy + LOG_EPS);
        if (0.5..=2.0).contains(&ratio) {
            return (100.0, 0.0);
        }
    }
    let ratio = (edge_energy + LOG_EPS) / (inner_energy + LOG_EPS);
    let error = ratio.ln().abs();
    let score = score_from_error(error, score_k);
    (score, error)
}

fn mean_from_sum(sum: f32, count: usize) -> f32 {
    if count == 0 {
        0.0
    } else {
        sum / count as f32
    }
}
