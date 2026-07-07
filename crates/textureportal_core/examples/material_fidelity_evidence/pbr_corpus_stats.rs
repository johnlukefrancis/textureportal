// Path: crates/textureportal_core/examples/material_fidelity_evidence/pbr_corpus_stats.rs
// Description: Independent decoded statistics for tracked PBR corpus evidence.

use std::path::Path;

use serde::Serialize;
use textureportal_core::{MapStats, MaterialMetadataSidecar};
#[derive(Serialize)]
pub struct IndependentMapStats {
    pub map: String,
    pub width: u32,
    pub height: u32,
    pub color_type: String,
    pub bit_depth: u8,
    pub file_hash_fnv64: String,
    pub channels: Vec<DecodedChannelStats>,
    pub normal_tilt_distribution: Option<Distribution>,
    pub ao_distribution: Option<Distribution>,
    pub roughness_distribution: Option<Distribution>,
    pub sidecar_disagreements: Vec<String>,
}

#[derive(Clone, Serialize)]
pub struct DecodedChannelStats {
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub zero_pct: f64,
    pub full_pct: f64,
}

#[derive(Clone, Serialize)]
pub struct Distribution {
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub stddev: f64,
    pub bins: Vec<DistributionBin>,
}

#[derive(Clone, Serialize)]
pub struct DistributionBin {
    pub label: String,
    pub count: usize,
    pub pct: f64,
}

pub fn decoded_stats_for_output(
    output_dir: &Path,
    map_name: &str,
    sidecar: &MaterialMetadataSidecar,
    file_hash: String,
) -> Result<IndependentMapStats, Box<dyn std::error::Error>> {
    let path = output_dir.join(map_name);
    let image = image::open(&path)?;
    let color_type = format!("{:?}", image.color());
    let sidecar_map = sidecar.maps.iter().find(|map| map.name == map_name);
    let (channels, bit_depth) = match map_name {
        "Height.png" => (gray16_channels(&image.to_luma16()), 16),
        "AO.png" | "Roughness.png" | "Metallic.png" => (gray8_channels(&image.to_luma8()), 8),
        _ => (rgb8_channels(&image.to_rgb8()), 8),
    };
    let mut sidecar_disagreements = sidecar_disagreements(map_name, &channels, sidecar_map);
    let normal_tilt_distribution = if map_name == "Normal.png" {
        Some(normal_tilt_distribution(&image.to_rgb8()))
    } else {
        None
    };
    let ao_distribution = if map_name == "AO.png" {
        Some(gray8_distribution(&image.to_luma8()))
    } else {
        None
    };
    let roughness_distribution = if map_name == "Roughness.png" {
        Some(gray8_distribution(&image.to_luma8()))
    } else {
        None
    };
    for (idx, channel) in channels.iter().enumerate() {
        if channel.mean < channel.min || channel.mean > channel.max {
            sidecar_disagreements.push(format!(
                "{map_name} independent channel {idx} has impossible min/mean/max"
            ));
        }
    }
    Ok(IndependentMapStats {
        map: map_name.to_string(),
        width: image.width(),
        height: image.height(),
        color_type,
        bit_depth,
        file_hash_fnv64: file_hash,
        channels,
        normal_tilt_distribution,
        ao_distribution,
        roughness_distribution,
        sidecar_disagreements,
    })
}

fn gray8_channels(image: &image::GrayImage) -> Vec<DecodedChannelStats> {
    let mut acc = Accumulator::new();
    for pixel in image.pixels() {
        acc.push(f64::from(pixel[0]) / 255.0);
    }
    vec![acc.finish()]
}

fn gray16_channels(
    image: &image::ImageBuffer<image::Luma<u16>, Vec<u16>>,
) -> Vec<DecodedChannelStats> {
    let mut acc = Accumulator::new();
    for pixel in image.pixels() {
        acc.push(f64::from(pixel[0]) / f64::from(u16::MAX));
    }
    vec![acc.finish()]
}

fn rgb8_channels(image: &image::RgbImage) -> Vec<DecodedChannelStats> {
    let mut channels = [Accumulator::new(), Accumulator::new(), Accumulator::new()];
    for pixel in image.pixels() {
        for ch in 0..3 {
            channels[ch].push(f64::from(pixel[ch]) / 255.0);
        }
    }
    channels.into_iter().map(Accumulator::finish).collect()
}

fn sidecar_disagreements(
    map_name: &str,
    independent: &[DecodedChannelStats],
    sidecar_map: Option<&MapStats>,
) -> Vec<String> {
    let mut out = Vec::new();
    let Some(sidecar_map) = sidecar_map else {
        out.push(format!(
            "{map_name} missing from TexturePortalMaterial.json maps"
        ));
        return out;
    };
    for (idx, channel) in sidecar_map.channels.iter().enumerate() {
        let eps = if sidecar_map.bit_depth == 16 {
            1.0 / f64::from(u16::MAX)
        } else {
            1.0 / 255.0
        };
        let mean = f64::from(channel.mean);
        let min = f64::from(channel.min);
        let max = f64::from(channel.max);
        if mean < min - eps || mean > max + eps {
            out.push(format!(
                "{map_name} sidecar channel {idx} impossible mean/min/max: {mean} not in {min}..{max}"
            ));
        }
        if let Some(decoded) = independent.get(idx) {
            compare_stat(&mut out, map_name, idx, "min", decoded.min, min, eps);
            compare_stat(&mut out, map_name, idx, "max", decoded.max, max, eps);
            compare_stat(&mut out, map_name, idx, "mean", decoded.mean, mean, eps);
        }
    }
    out
}

fn compare_stat(
    out: &mut Vec<String>,
    map_name: &str,
    channel: usize,
    field: &str,
    decoded: f64,
    sidecar: f64,
    eps: f64,
) {
    if (decoded - sidecar).abs() > eps {
        out.push(format!(
            "{map_name} channel {channel} {field} decoded={decoded:.10} sidecar={sidecar:.10}"
        ));
    }
}

fn normal_tilt_distribution(image: &image::RgbImage) -> Distribution {
    let mut values = Vec::with_capacity((image.width() * image.height()) as usize);
    for pixel in image.pixels() {
        let x = f64::from(pixel[0]) / 255.0 * 2.0 - 1.0;
        let y = f64::from(pixel[1]) / 255.0 * 2.0 - 1.0;
        let z = f64::from(pixel[2]) / 255.0 * 2.0 - 1.0;
        let len = (x * x + y * y + z * z).sqrt().max(1e-12);
        values.push((z / len).clamp(-1.0, 1.0).acos().to_degrees());
    }
    distribution(&values, &[0.0, 5.0, 10.0, 20.0, 35.0, 50.0, 90.0], "deg")
}

fn gray8_distribution(image: &image::GrayImage) -> Distribution {
    let values: Vec<f64> = image
        .pixels()
        .map(|pixel| f64::from(pixel[0]) / 255.0)
        .collect();
    distribution(&values, &[0.0, 0.25, 0.5, 0.75, 0.9, 1.0], "unit")
}

fn distribution(values: &[f64], edges: &[f64], suffix: &str) -> Distribution {
    let mut acc = Accumulator::new();
    for value in values {
        acc.push(*value);
    }
    let stats = acc.finish();
    let mut bins = Vec::new();
    for pair in edges.windows(2) {
        let count = values
            .iter()
            .filter(|value| **value >= pair[0] && **value < pair[1])
            .count();
        bins.push(DistributionBin {
            label: format!("{:.3}-{:.3} {suffix}", pair[0], pair[1]),
            count,
            pct: count as f64 * 100.0 / values.len().max(1) as f64,
        });
    }
    Distribution {
        min: stats.min,
        max: stats.max,
        mean: stats.mean,
        stddev: stddev(values, stats.mean),
        bins,
    }
}

fn stddev(values: &[f64], mean: f64) -> f64 {
    let mut acc = KahanSum::new();
    for value in values {
        let delta = *value - mean;
        acc.add(delta * delta);
    }
    (acc.sum() / values.len().max(1) as f64).sqrt()
}

#[derive(Clone, Copy)]
struct Accumulator {
    min: f64,
    max: f64,
    sum: KahanSum,
    zero: usize,
    full: usize,
    count: usize,
}

impl Accumulator {
    fn new() -> Self {
        Self {
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
            sum: KahanSum::new(),
            zero: 0,
            full: 0,
            count: 0,
        }
    }

    fn push(&mut self, value: f64) {
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        self.sum.add(value);
        self.zero += usize::from(value <= 0.0);
        self.full += usize::from(value >= 1.0);
        self.count += 1;
    }

    fn finish(self) -> DecodedChannelStats {
        let count = self.count.max(1) as f64;
        DecodedChannelStats {
            min: self.min,
            max: self.max,
            mean: self.sum.sum() / count,
            zero_pct: self.zero as f64 * 100.0 / count,
            full_pct: self.full as f64 * 100.0 / count,
        }
    }
}

#[derive(Clone, Copy)]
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
