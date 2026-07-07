// Path: crates/textureportal_core/examples/material_fidelity_evidence/pbr_luminance_metrics.rs
// Description: Luminance correlation splits for compact PBR corpus evidence.

use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct LuminanceCorrelationSplit {
    pub raw_luminance_correlation: f64,
    pub broad_lighting_leakage: f64,
    pub detail_luminance_correlation: f64,
}

pub fn luminance_correlation_split(
    map: &[f64],
    source_luminance: &[f64],
    width: usize,
    height: usize,
) -> LuminanceCorrelationSplit {
    let source_broad = broad_component(source_luminance, width, height);
    let map_broad = broad_component(map, width, height);
    let source_detail = subtract(source_luminance, &source_broad);
    let map_detail = subtract(map, &map_broad);
    LuminanceCorrelationSplit {
        raw_luminance_correlation: correlation(map, source_luminance),
        broad_lighting_leakage: correlation(&map_broad, &source_broad),
        detail_luminance_correlation: correlation(&map_detail, &source_detail),
    }
}

pub fn correlation(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let mean_a = mean(a);
    let mean_b = mean(b);
    let mut num = 0.0;
    let mut aa = 0.0;
    let mut bb = 0.0;
    for (left, right) in a.iter().zip(b) {
        let da = *left - mean_a;
        let db = *right - mean_b;
        num += da * db;
        aa += da * da;
        bb += db * db;
    }
    if aa <= 1e-18 || bb <= 1e-18 {
        0.0
    } else {
        num / (aa * bb).sqrt()
    }
}

fn broad_component(values: &[f64], width: usize, height: usize) -> Vec<f64> {
    let radius = ((width.min(height) as f64) * 0.125).round().max(3.0) as usize;
    let mut current = values.to_vec();
    for _ in 0..3 {
        current = box_blur_vertical(
            &box_blur_horizontal(&current, width, height, radius),
            width,
            height,
            radius,
        );
    }
    current
}

fn box_blur_horizontal(values: &[f64], width: usize, height: usize, radius: usize) -> Vec<f64> {
    let mut output = vec![0.0; values.len()];
    let window = (radius * 2 + 1) as f64;
    for y in 0..height {
        let row = y * width;
        let mut sum = 0.0;
        for offset in 0..=(radius * 2) {
            sum += values[row + wrap(offset as isize - radius as isize, width)];
        }
        for x in 0..width {
            output[row + x] = sum / window;
            let remove_x = wrap(x as isize - radius as isize, width);
            let add_x = wrap(x as isize + radius as isize + 1, width);
            sum += values[row + add_x] - values[row + remove_x];
        }
    }
    output
}

fn box_blur_vertical(values: &[f64], width: usize, height: usize, radius: usize) -> Vec<f64> {
    let mut output = vec![0.0; values.len()];
    let window = (radius * 2 + 1) as f64;
    for x in 0..width {
        let mut sum = 0.0;
        for offset in 0..=(radius * 2) {
            sum += values[wrap(offset as isize - radius as isize, height) * width + x];
        }
        for y in 0..height {
            output[y * width + x] = sum / window;
            let remove_y = wrap(y as isize - radius as isize, height);
            let add_y = wrap(y as isize + radius as isize + 1, height);
            sum += values[add_y * width + x] - values[remove_y * width + x];
        }
    }
    output
}

fn subtract(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(left, right)| left - right).collect()
}

fn wrap(value: isize, max: usize) -> usize {
    let max = max as isize;
    let mut value = value % max;
    if value < 0 {
        value += max;
    }
    value as usize
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len().max(1) as f64
}
