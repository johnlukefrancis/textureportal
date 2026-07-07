// Path: crates/textureportal_core/src/analysis/tileability_tests.rs
// Description: Tests for tileability analysis.

use super::analyze_tileability;
use crate::core::image::RgbImage;

fn solid_image(width: usize, height: usize, color: [f32; 3]) -> RgbImage {
    RgbImage::new(width, height, color)
}

fn horizontal_ramp(width: usize, height: usize, left: f32, right: f32) -> RgbImage {
    let span = (width.saturating_sub(1).max(1)) as f32;
    RgbImage::from_fn(width, height, |x, _| {
        let t = x as f32 / span;
        let v = left + (right - left) * t;
        [v, v, v]
    })
}

fn checkerboard(width: usize, height: usize, cell: usize, low: f32, high: f32) -> RgbImage {
    let cell = cell.max(1);
    RgbImage::from_fn(width, height, |x, y| {
        let cx = (x / cell) % 2;
        let cy = (y / cell) % 2;
        let v = if (cx + cy) & 1 == 0 { low } else { high };
        [v, v, v]
    })
}

fn blur_border(image: &RgbImage, band: usize, value: f32) -> RgbImage {
    let width = image.width();
    let height = image.height();
    let band = band.max(1);
    RgbImage::from_fn(width, height, |x, y| {
        if x < band
            || x >= width.saturating_sub(band)
            || y < band
            || y >= height.saturating_sub(band)
        {
            [value, value, value]
        } else {
            image.get(x, y)
        }
    })
}

fn darken_border_multiplicative(image: &RgbImage, band: usize, factor: f32) -> RgbImage {
    let width = image.width();
    let height = image.height();
    let band = band.max(1);
    let factor = factor.clamp(0.0, 1.0);
    RgbImage::from_fn(width, height, |x, y| {
        if x < band
            || x >= width.saturating_sub(band)
            || y < band
            || y >= height.saturating_sub(band)
        {
            let pixel = image.get(x, y);
            [pixel[0] * factor, pixel[1] * factor, pixel[2] * factor]
        } else {
            image.get(x, y)
        }
    })
}

fn smooth_tile(width: usize, height: usize) -> RgbImage {
    let w = (width.saturating_sub(1).max(1)) as f32;
    let h = (height.saturating_sub(1).max(1)) as f32;
    let tau = std::f32::consts::TAU;
    RgbImage::from_fn(width, height, |x, y| {
        let fx = x as f32 / w;
        let fy = y as f32 / h;
        let v = 0.5 + 0.25 * (tau * fx).cos() + 0.25 * (tau * fy).cos();
        [v, v, v]
    })
}

fn framed_hf_tile(width: usize, height: usize, frame_band: usize) -> RgbImage {
    let frame_band = frame_band.max(1);
    RgbImage::from_fn(width, height, |x, y| {
        let dx = x.min(width.saturating_sub(1).saturating_sub(x));
        let dy = y.min(height.saturating_sub(1).saturating_sub(y));
        let edge_distance = dx.min(dy);
        let (low, high) = if edge_distance < frame_band {
            (0.1, 0.3)
        } else {
            (0.7, 0.9)
        };
        let checker = ((x / 2) + (y / 2)) % 2;
        let value = if checker == 0 { low } else { high };
        [value, value, value]
    })
}

fn mean_matched_jumbled_rim_tile(width: usize, height: usize, frame_band: usize) -> RgbImage {
    let max_band = width.min(height) / 2;
    let frame_band = frame_band.max(1).min(max_band.max(1));
    RgbImage::from_fn(width, height, |x, y| {
        let border_pixel = x < frame_band
            || x >= width.saturating_sub(frame_band)
            || y < frame_band
            || y >= height.saturating_sub(frame_band);
        let parity = (x + y) % 2;
        let border_value = if parity == 0 { 0.0 } else { 1.0 };
        let inner_value = 1.0 - border_value;
        let value = if border_pixel {
            border_value
        } else {
            inner_value
        };
        [value, value, value]
    })
}

#[test]
fn low_frequency_framed_border_scores_as_not_tileable() {
    let base = smooth_tile(128, 128);
    let framed = darken_border_multiplicative(&base, 8, 0.45);
    let report = analyze_tileability(&framed);
    assert!(
        report.score_percent < 40.0,
        "expected framed border to score low, report: {report:?}"
    );
    assert!(
        report.score_percent <= report.continuity_score_percent + 1e-4,
        "overall score must be continuity-capped, report: {report:?}"
    );
    assert!(
        report.frame_score_percent < 65.0,
        "expected framed border to depress frame score, report: {report:?}"
    );
}

#[test]
fn frame_score_penalizes_edge_anchored_frame() {
    let framed = framed_hf_tile(192, 192, 16);
    let report = analyze_tileability(&framed);
    assert!(report.frame_score_percent < 30.0, "report: {report:?}");
    assert!(report.seamless_score_percent < 65.0, "report: {report:?}");
}

#[test]
fn frame_score_penalizes_mean_matched_jumbled_rim() {
    let framed = mean_matched_jumbled_rim_tile(64, 64, 8);
    let report = analyze_tileability(&framed);
    assert!(
        report.frame_score_percent < 30.0,
        "expected per-pixel frame metric to penalize structured rim mismatch, report: {report:?}"
    );
}

#[test]
fn perfect_tile_scores_high() {
    let image = solid_image(64, 64, [0.25, 0.4, 0.6]);
    let report = analyze_tileability(&image);
    assert!(report.score_percent > 99.0);
    assert!(report.error_lr.abs() < 1e-6);
    assert!(report.error_tb.abs() < 1e-6);
    assert!(report.band_hf_similarity_score_percent > 99.0);
    assert!(report.continuity_score_percent > 99.0);
    assert!(report.frame_score_percent > 99.0);
}

#[test]
fn obvious_seam_scores_lower() {
    let perfect = solid_image(64, 64, [0.5, 0.5, 0.5]);
    let strong = horizontal_ramp(64, 64, 0.0, 1.0);
    let report_perfect = analyze_tileability(&perfect);
    let report_strong = analyze_tileability(&strong);
    assert!(report_strong.score_percent < report_perfect.score_percent);
    assert!(report_strong.score_percent < 80.0);
}

#[test]
fn seam_scores_are_monotonic() {
    let mild = horizontal_ramp(64, 64, 0.4, 0.6);
    let strong = horizontal_ramp(64, 64, 0.0, 1.0);
    let report_mild = analyze_tileability(&mild);
    let report_strong = analyze_tileability(&strong);
    assert!(report_strong.score_percent < report_mild.score_percent);
}

#[test]
fn blur_to_win_is_penalized() {
    let base = checkerboard(64, 64, 4, 0.2, 0.8);
    let blurred = blur_border(&base, 8, 0.5);
    let report = analyze_tileability(&blurred);
    assert!(report.edge_match_score_percent > 90.0, "report: {report:?}");
    assert!(
        report.band_hf_similarity_score_percent < 60.0,
        "report: {report:?}"
    );
    assert!(report.seamless_score_percent < 70.0, "report: {report:?}");
}

#[test]
fn tileable_smooth_scores_high() {
    let base = smooth_tile(64, 64);
    let report = analyze_tileability(&base);
    assert!(report.seamless_score_percent > 90.0, "report: {report:?}");
    assert!(report.edge_match_score_percent > 90.0, "report: {report:?}");
    assert!(
        report.band_hf_similarity_score_percent > 80.0,
        "report: {report:?}"
    );
    assert!(report.continuity_score_percent > 90.0, "report: {report:?}");
}
