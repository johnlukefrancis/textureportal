// Path: crates/textureportal_core/src/derive/quality.rs
// Description: Quality gate and map statistics.

use crate::config::effective_intent::EffectiveSurfaceIntent;
use crate::config::quality::{
    ChannelStats, DeriveQuality, MapStats, NormalStats, QualityIssue, QualitySeverity,
    QualityVerdict,
};
use crate::core::image::{FloatImage, RgbImage};

pub struct QualityInputs<'a> {
    pub base_color: &'a RgbImage,
    pub height: &'a FloatImage,
    pub normal: &'a RgbImage,
    pub ao: &'a FloatImage,
    pub roughness: &'a FloatImage,
    pub metallic: &'a FloatImage,
    pub orm: &'a RgbImage,
    pub effective_intent: &'a EffectiveSurfaceIntent,
}

pub fn evaluate_quality(inputs: QualityInputs<'_>) -> DeriveQuality {
    let maps = vec![
        rgb_stats("BaseColor.png", inputs.base_color, "srgb", 8),
        gray_stats("Height.png", inputs.height, "linear", 16),
        rgb_stats("Normal.png", inputs.normal, "linear", 8),
        gray_stats("AO.png", inputs.ao, "linear", 8),
        gray_stats("Roughness.png", inputs.roughness, "linear", 8),
        gray_stats("Metallic.png", inputs.metallic, "linear", 8),
        rgb_stats("ORM.png", inputs.orm, "linear", 8),
    ];
    let normal = normal_stats(inputs.normal);
    let mut issues = Vec::new();
    push_finite_issues(&mut issues, &maps);
    if normal.mean_len < 0.995 || normal.mean_len > 1.005 || max_len_delta(&normal) > 0.012 {
        issues.push(QualityIssue {
            code: "normal_length_out_of_tolerance".to_string(),
            severity: QualitySeverity::Fail,
            message: "Decoded normal lengths must remain unit length.".to_string(),
        });
    }
    if endpoint_pct(inputs.height, 0.0) > 0.05 || endpoint_pct(inputs.height, 1.0) > 0.05 {
        issues.push(QualityIssue {
            code: "height_endpoint_saturation".to_string(),
            severity: QualitySeverity::Warn,
            message: "Height uses routine endpoint saturation instead of reserved headroom."
                .to_string(),
        });
    }
    if inputs.effective_intent.has_warnings() {
        issues.push(QualityIssue {
            code: "effective_intent_warning".to_string(),
            severity: QualitySeverity::Warn,
            message: "Source or polarity assumptions have low confidence or warnings.".to_string(),
        });
    }
    let verdict = if issues
        .iter()
        .any(|issue| issue.severity == QualitySeverity::Fail)
    {
        QualityVerdict::Fail
    } else if issues.is_empty() {
        QualityVerdict::Pass
    } else {
        QualityVerdict::Warn
    };
    DeriveQuality {
        verdict,
        issues,
        maps,
        normal,
    }
}

pub fn gray_stats(name: &str, image: &FloatImage, color_space: &str, bit_depth: u8) -> MapStats {
    MapStats {
        name: name.to_string(),
        width: image.width(),
        height: image.height(),
        color_space: color_space.to_string(),
        bit_depth,
        content_hash: hash_f32_values(image.data()),
        channels: vec![channel_stats(image.data())],
    }
}

pub fn rgb_stats(name: &str, image: &RgbImage, color_space: &str, bit_depth: u8) -> MapStats {
    let mut channels = Vec::with_capacity(3);
    for ch in 0..3 {
        let values: Vec<f32> = image.data().iter().skip(ch).step_by(3).copied().collect();
        channels.push(channel_stats(&values));
    }
    MapStats {
        name: name.to_string(),
        width: image.width(),
        height: image.height(),
        color_space: color_space.to_string(),
        bit_depth,
        content_hash: hash_f32_values(image.data()),
        channels,
    }
}

pub fn normal_stats(normal: &RgbImage) -> NormalStats {
    let mut min_len = f32::INFINITY;
    let mut max_len: f32 = 0.0;
    let mut sum_len = 0.0;
    let mut sum_tilt = 0.0;
    let mut max_tilt: f32 = 0.0;
    for rgb in normal.data().chunks_exact(3) {
        let x = rgb[0] * 2.0 - 1.0;
        let y = rgb[1] * 2.0 - 1.0;
        let z = rgb[2] * 2.0 - 1.0;
        let len = (x * x + y * y + z * z).sqrt();
        min_len = min_len.min(len);
        max_len = max_len.max(len);
        sum_len += len;
        let tilt = (z / len.max(1e-7)).clamp(-1.0, 1.0).acos().to_degrees();
        sum_tilt += tilt;
        max_tilt = max_tilt.max(tilt);
    }
    let count = normal.width().saturating_mul(normal.height()).max(1) as f32;
    NormalStats {
        min_len,
        max_len,
        mean_len: sum_len / count,
        mean_tilt_deg: sum_tilt / count,
        max_tilt_deg: max_tilt,
    }
}

fn channel_stats(values: &[f32]) -> ChannelStats {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    let mut sum = KahanSum::new();
    let mut zero = 0usize;
    let mut full = 0usize;
    for value in values {
        min = min.min(*value);
        max = max.max(*value);
        sum.add(f64::from(*value));
        if *value <= 0.0 {
            zero += 1;
        }
        if *value >= 1.0 {
            full += 1;
        }
    }
    let count = values.len().max(1) as f32;
    ChannelStats {
        min,
        max,
        mean: (sum.sum() / f64::from(count)) as f32,
        zero_pct: zero as f32 * 100.0 / count,
        full_pct: full as f32 * 100.0 / count,
    }
}

struct KahanSum {
    sum: f64,
    c: f64,
}

impl KahanSum {
    const fn new() -> Self {
        Self { sum: 0.0, c: 0.0 }
    }

    fn add(&mut self, value: f64) {
        let y = value - self.c;
        let t = self.sum + y;
        self.c = (t - self.sum) - y;
        self.sum = t;
    }

    fn sum(self) -> f64 {
        self.sum
    }
}

fn push_finite_issues(issues: &mut Vec<QualityIssue>, maps: &[MapStats]) {
    for map in maps {
        for channel in &map.channels {
            if !(channel.min.is_finite() && channel.max.is_finite() && channel.mean.is_finite()) {
                issues.push(QualityIssue {
                    code: "map_contains_non_finite_values".to_string(),
                    severity: QualitySeverity::Fail,
                    message: format!("{} contains non-finite values.", map.name),
                });
                return;
            }
        }
    }
}

fn max_len_delta(stats: &NormalStats) -> f32 {
    (stats.min_len - 1.0).abs().max((stats.max_len - 1.0).abs())
}

fn endpoint_pct(image: &FloatImage, endpoint: f32) -> f32 {
    let count = image
        .data()
        .iter()
        .filter(|value| (**value - endpoint).abs() <= f32::EPSILON)
        .count();
    count as f32 * 100.0 / image.data().len().max(1) as f32
}

fn hash_f32_values(values: &[f32]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for value in values {
        for byte in value.to_bits().to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x1000_0000_01b3);
        }
    }
    format!("{hash:016x}")
}
