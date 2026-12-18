use rayon::prelude::*;

use crate::config::options::{SourceMode, StructurePolarity, SurfaceIntent};
use crate::config::profiles::profile_values;
use crate::core::color::{clamp01, linear_to_srgb, srgb_to_linear};
use crate::core::image::{FloatImage, RgbImage};

pub const OUT_CHANNELS: usize = 16;

pub struct NeuralPbrOutputs {
    pub base_color: RgbImage,
    pub height: FloatImage,
    pub normal: RgbImage,
    pub ao: FloatImage,
    pub roughness: FloatImage,
    pub base_color_preserved: bool,
}

#[inline]
fn idx_coord(v: isize, len: usize, seamless: bool) -> usize {
    if seamless {
        v.rem_euclid(len as isize) as usize
    } else {
        v.clamp(0, len as isize - 1) as usize
    }
}

#[inline]
fn reflect_coord(v: isize, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let period = (len as isize - 1) * 2;
    let m = v.rem_euclid(period);
    if m < len as isize {
        m as usize
    } else {
        (period - m) as usize
    }
}

pub fn is_likely_seamless(source_linear: &RgbImage) -> bool {
    let w = source_linear.width();
    let h = source_linear.height();
    if w < 16 || h < 16 {
        return true;
    }
    let mut lr_sum = 0.0f64;
    let mut tb_sum = 0.0f64;
    for y in 0..h {
        let a = source_linear.get(0, y);
        let b = source_linear.get(w - 1, y);
        lr_sum += ((a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()) as f64 / 3.0;
    }
    for x in 0..w {
        let a = source_linear.get(x, 0);
        let b = source_linear.get(x, h - 1);
        tb_sum += ((a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()) as f64 / 3.0;
    }
    let lr_mae = lr_sum / h as f64;
    let tb_mae = tb_sum / w as f64;
    lr_mae < 0.14 && tb_mae < 0.14
}

pub fn prepare_input_nchw(
    linear_img: &RgbImage,
    target_res: usize,
    seamless: bool,
) -> (Vec<f32>, usize) {
    let sw = linear_img.width();
    let sh = linear_img.height();
    let pad_px = if seamless { 0 } else { (target_res / 10).max(16) };
    let inner = target_res - 2 * pad_px;
    let plane = target_res * target_res;
    let mut out = vec![0.0f32; 3 * plane];
    let (r_plane, gb_plane) = out.split_at_mut(plane);
    let (g_plane, b_plane) = gb_plane.split_at_mut(plane);

    r_plane
        .par_chunks_mut(target_res)
        .zip(g_plane.par_chunks_mut(target_res))
        .zip(b_plane.par_chunks_mut(target_res))
        .enumerate()
        .for_each(|(y, ((r_row, g_row), b_row))| {
            let iy = if seamless {
                y as isize
            } else {
                reflect_coord(y as isize - pad_px as isize, inner) as isize
            };
            let scale_y = sh as f32 / inner as f32;
            let scale_x = sw as f32 / inner as f32;
            for x in 0..target_res {
                let ix = if seamless {
                    x as isize
                } else {
                    reflect_coord(x as isize - pad_px as isize, inner) as isize
                };
                let rgb = if scale_x >= 1.0 && scale_y >= 1.0 {
                    sample_area_srgb(linear_img, ix as usize, iy as usize, scale_x, scale_y)
                } else {
                    sample_bilinear_srgb(
                        linear_img,
                        (ix as f32 + 0.5) * scale_x - 0.5,
                        (iy as f32 + 0.5) * scale_y - 0.5,
                        seamless,
                    )
                };
                r_row[x] = rgb[0];
                g_row[x] = rgb[1];
                b_row[x] = rgb[2];
            }
        });

    (out, pad_px)
}

fn sample_area_srgb(
    linear_img: &RgbImage,
    x: usize,
    y: usize,
    scale_x: f32,
    scale_y: f32,
) -> [f32; 3] {
    let sw = linear_img.width();
    let sh = linear_img.height();
    let x0 = (x as f32 * scale_x).floor() as usize;
    let x1 = (((x + 1) as f32 * scale_x).ceil() as usize).clamp(x0 + 1, sw);
    let y0 = (y as f32 * scale_y).floor() as usize;
    let y1 = (((y + 1) as f32 * scale_y).ceil() as usize).clamp(y0 + 1, sh);
    let mut r = 0.0f32;
    let mut g = 0.0f32;
    let mut b = 0.0f32;
    let mut count = 0.0f32;
    for sy in y0..y1 {
        for sx in x0..x1 {
            let px = linear_img.get(sx, sy);
            r += linear_to_srgb(clamp01(px[0]));
            g += linear_to_srgb(clamp01(px[1]));
            b += linear_to_srgb(clamp01(px[2]));
            count += 1.0;
        }
    }
    let inv = 1.0 / count.max(1.0);
    [clamp01(r * inv), clamp01(g * inv), clamp01(b * inv)]
}

fn sample_bilinear_srgb(linear_img: &RgbImage, fx: f32, fy: f32, seamless: bool) -> [f32; 3] {
    let sw = linear_img.width();
    let sh = linear_img.height();
    let x0i = fx.floor() as isize;
    let y0i = fy.floor() as isize;
    let tx = fx - x0i as f32;
    let ty = fy - y0i as f32;
    let x0 = idx_coord(x0i, sw, seamless);
    let x1 = idx_coord(x0i + 1, sw, seamless);
    let y0 = idx_coord(y0i, sh, seamless);
    let y1 = idx_coord(y0i + 1, sh, seamless);
    let p00 = linear_img.get(x0, y0);
    let p01 = linear_img.get(x1, y0);
    let p10 = linear_img.get(x0, y1);
    let p11 = linear_img.get(x1, y1);
    let w00 = (1.0 - tx) * (1.0 - ty);
    let w01 = tx * (1.0 - ty);
    let w10 = (1.0 - tx) * ty;
    let w11 = tx * ty;
    let mut out = [0.0f32; 3];
    for c in 0..3 {
        let s00 = linear_to_srgb(clamp01(p00[c]));
        let s01 = linear_to_srgb(clamp01(p01[c]));
        let s10 = linear_to_srgb(clamp01(p10[c]));
        let s11 = linear_to_srgb(clamp01(p11[c]));
        out[c] = clamp01(s00 * w00 + s01 * w01 + s10 * w10 + s11 * w11);
    }
    out
}

pub fn decode_and_fuse_v3(
    nchw: &[f32],
    res: usize,
    pad_px: usize,
    source_linear: &RgbImage,
    intent: &SurfaceIntent,
    seamless: bool,
) -> NeuralPbrOutputs {
    let inner = res - 2 * pad_px;
    let plane = res * res;
    let prof = profile_values(intent.material_profile);
    let tile_scale_x = if (intent.tile_span_m.x_m - prof.tile_span_m.x_m).abs() < 1e-5 {
        1.0
    } else {
        (prof.tile_span_m.x_m / intent.tile_span_m.x_m.max(1e-4)).clamp(0.1, 4.0)
    };
    let tile_scale_y = if (intent.tile_span_m.y_m - prof.tile_span_m.y_m).abs() < 1e-5 {
        1.0
    } else {
        (prof.tile_span_m.y_m / intent.tile_span_m.y_m.max(1e-4)).clamp(0.1, 4.0)
    };
    let relief_gain = if (intent.relief_amplitude_m - prof.relief_amplitude_m).abs() < 1e-5 {
        1.0
    } else {
        (intent.relief_amplitude_m / prof.relief_amplitude_m.max(1e-4)).clamp(0.0, 3.0)
    };
    let height_gain = relief_gain.min(1.0);
    let polarity_sign = match intent.structure_polarity {
        StructurePolarity::DarkIsHigh => -1.0f32,
        StructurePolarity::LightIsHigh | StructurePolarity::Auto => 1.0f32,
    };
    let ao_pow = if (intent.ao_distance_m - prof.ao_distance_m).abs() < 1e-5 {
        1.0
    } else {
        (intent.ao_distance_m / prof.ao_distance_m.max(1e-4)).clamp(0.35, 2.5)
    };
    let rough_bias = if (intent.roughness_prior.baseline - prof.roughness_prior.baseline).abs() < 1e-5 {
        0.0
    } else {
        intent.roughness_prior.baseline - prof.roughness_prior.baseline
    };
    let rough_var_scale =
        if (intent.roughness_prior.variation - prof.roughness_prior.variation).abs() < 1e-5 {
            1.0
        } else {
            (intent.roughness_prior.variation / prof.roughness_prior.variation.max(0.01))
                .clamp(0.0, 2.5)
        };
    let apply_delight = !matches!(intent.source_mode, SourceMode::Albedo);

    let mut r_sum = 0.0f64;
    let r_base = 15 * plane;
    for y in pad_px..(res - pad_px) {
        let row = r_base + y * res;
        for x in pad_px..(res - pad_px) {
            r_sum += nchw[row + x] as f64;
        }
    }
    let r_mean = (r_sum / (inner * inner).max(1) as f64) as f32;

    let w = source_linear.width();
    let h = source_linear.height();
    let mut base_vec = vec![0.0f32; w * h * 3];
    let mut height_vec = vec![0.0f32; w * h];
    let mut normal_vec = vec![0.0f32; w * h * 3];
    let mut ao_vec = vec![1.0f32; w * h];
    let mut rough_vec = vec![0.7f32; w * h];

    let sample_all = |x: usize, y: usize| -> [f32; OUT_CHANNELS] {
        let fx = (x as f32 + 0.5) * (inner as f32 / w as f32) - 0.5;
        let fy = (y as f32 + 0.5) * (inner as f32 / h as f32) - 0.5;
        let x0i = fx.floor() as isize;
        let y0i = fy.floor() as isize;
        let tx = fx - x0i as f32;
        let ty = fy - y0i as f32;
        let x0 = idx_coord(x0i, inner, seamless) + pad_px;
        let x1 = idx_coord(x0i + 1, inner, seamless) + pad_px;
        let y0 = idx_coord(y0i, inner, seamless) + pad_px;
        let y1 = idx_coord(y0i + 1, inner, seamless) + pad_px;
        let w00 = (1.0 - tx) * (1.0 - ty);
        let w01 = tx * (1.0 - ty);
        let w10 = (1.0 - tx) * ty;
        let w11 = tx * ty;
        let i00 = y0 * res + x0;
        let i01 = y0 * res + x1;
        let i10 = y1 * res + x0;
        let i11 = y1 * res + x1;
        let mut s = [0.0f32; OUT_CHANNELS];
        for c in 0..OUT_CHANNELS {
            let off = c * plane;
            s[c] = nchw[off + i00] * w00
                + nchw[off + i01] * w01
                + nchw[off + i10] * w10
                + nchw[off + i11] * w11;
        }
        s
    };

    base_vec
        .par_chunks_mut(w * 3)
        .zip(height_vec.par_chunks_mut(w))
        .zip(normal_vec.par_chunks_mut(w * 3))
        .zip(ao_vec.par_chunks_mut(w))
        .zip(rough_vec.par_chunks_mut(w))
        .enumerate()
        .for_each(|(y, ((((b_row, h_row), n_row), ao_row), r_row))| {
            for x in 0..w {
                let s = sample_all(x, y);
                let src_lin = source_linear.get(x, y);
                let o3 = x * 3;
                if apply_delight {
                    let keep = clamp01(s[9]);
                    let inv_keep = 1.0 - keep;
                    for c in 0..3 {
                        let sc = linear_to_srgb(clamp01(src_lin[c]));
                        let relit = clamp01(sc * s[c].exp() + s[3 + c]);
                        let direct = clamp01(s[6 + c]);
                        let blended = clamp01(keep * relit + inv_keep * direct);
                        b_row[o3 + c] = srgb_to_linear(blended);
                    }
                } else {
                    b_row[o3] = src_lin[0];
                    b_row[o3 + 1] = src_lin[1];
                    b_row[o3 + 2] = src_lin[2];
                }

                let h_pol = if polarity_sign < 0.0 { 1.0 - s[10] } else { s[10] };
                h_row[x] = (0.5 + (h_pol - 0.5) * height_gain).clamp(0.005, 0.995);

                let nx = s[11] * relief_gain * tile_scale_x * polarity_sign;
                let ny_gl = s[12] * relief_gain * tile_scale_y * polarity_sign;
                let nz = s[13].max(0.05);
                let inv = (nx * nx + ny_gl * ny_gl + nz * nz)
                    .sqrt()
                    .max(1e-6)
                    .recip();
                let nx_u = nx * inv;
                let ny_dx = -ny_gl * inv;
                let nz_u = nz * inv;
                n_row[o3] = clamp01(nx_u * 0.5 + 0.5);
                n_row[o3 + 1] = clamp01(ny_dx * 0.5 + 0.5);
                n_row[o3 + 2] = clamp01(nz_u * 0.5 + 0.5);

                ao_row[x] = clamp01(s[14]).powf(ao_pow).clamp(0.02, 1.0);

                let r_adj = r_mean + (s[15] - r_mean) * rough_var_scale + rough_bias;
                r_row[x] = r_adj.clamp(0.04, 0.99);
            }
        });

    NeuralPbrOutputs {
        base_color: RgbImage::from_vec(w, h, base_vec).expect("neural base dimensions"),
        height: FloatImage::from_vec(w, h, height_vec).expect("neural height dimensions"),
        normal: RgbImage::from_vec(w, h, normal_vec).expect("neural normal dimensions"),
        ao: FloatImage::from_vec(w, h, ao_vec).expect("neural ao dimensions"),
        roughness: FloatImage::from_vec(w, h, rough_vec).expect("neural roughness dimensions"),
        base_color_preserved: !apply_delight,
    }
}
