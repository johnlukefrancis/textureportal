// Path: crates/textureportal_core/src/io/fs.rs
// Description: Filesystem IO helpers for loading/saving images.

use std::path::Path;
use std::sync::OnceLock;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::ImageReader;
use image::{ColorType, ImageEncoder, ImageFormat};
use rayon::prelude::*;
use std::io::Cursor;

use crate::core::color::{clamp01, linear_to_srgb, srgb_to_linear};
use crate::core::image::{FloatImage, RgbImage};
use crate::io::error::{Result, TexturePortalError};

#[derive(Clone, Debug)]
pub struct LoadedRgbImage {
    pub image: RgbImage,
    pub source_png_rgb8: bool,
}

pub fn load_rgb_linear(path: &Path) -> Result<RgbImage> {
    Ok(load_rgb_linear_with_source(path)?.image)
}

pub fn load_gray_linear(path: &Path) -> Result<FloatImage> {
    load_gray_linear8(path)
}

pub fn load_gray_linear8(path: &Path) -> Result<FloatImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let decoded = reader.decode()?;
    let gray = decoded.to_luma8();
    let width = gray.width() as usize;
    let height = gray.height() as usize;
    let data = gray
        .as_raw()
        .iter()
        .map(|value| *value as f32 / 255.0)
        .collect();
    FloatImage::from_vec(width, height, data)
}

pub fn load_gray_linear16(path: &Path) -> Result<FloatImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let decoded = reader.decode()?;
    let gray = decoded.to_luma16();
    let width = gray.width() as usize;
    let height = gray.height() as usize;
    let data = gray
        .as_raw()
        .iter()
        .map(|value| *value as f32 / 65535.0)
        .collect();
    FloatImage::from_vec(width, height, data)
}

pub fn load_rgb_linear_channels(path: &Path) -> Result<RgbImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let decoded = reader.decode()?;
    let rgb8 = decoded.to_rgb8();
    let width = rgb8.width() as usize;
    let height = rgb8.height() as usize;
    let data = rgb8
        .as_raw()
        .iter()
        .map(|value| *value as f32 / 255.0)
        .collect();
    RgbImage::from_vec(width, height, data)
}

pub fn image_color_type(path: &Path) -> Result<ColorType> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    Ok(reader.decode()?.color())
}

pub fn load_rgb_linear_with_source(path: &Path) -> Result<LoadedRgbImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let format = reader.format();
    let decoded = reader.decode()?;
    let source_png_rgb8 = format == Some(ImageFormat::Png) && decoded.color() == ColorType::Rgb8;
    let rgb8 = decoded.to_rgb8();
    let image = rgb8_to_linear(&rgb8);
    Ok(LoadedRgbImage {
        image,
        source_png_rgb8,
    })
}

pub fn load_rgb_linear_from_memory(bytes: &[u8]) -> Result<LoadedRgbImage> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let format = reader.format();
    let decoded = reader.decode()?;
    let source_png_rgb8 = format == Some(ImageFormat::Png) && decoded.color() == ColorType::Rgb8;
    let rgb8 = decoded.to_rgb8();
    let image = rgb8_to_linear(&rgb8);
    Ok(LoadedRgbImage {
        image,
        source_png_rgb8,
    })
}

pub fn save_rgb_srgb(path: &Path, image: &RgbImage) -> Result<()> {
    let data = encode_rgb_srgb(image);
    encode_png(
        path,
        &data,
        image.width() as u32,
        image.height() as u32,
        ColorType::Rgb8,
    )
}

pub fn encode_rgb_srgb_png(image: &RgbImage) -> Result<Vec<u8>> {
    encode_png_to_memory(
        &encode_rgb_srgb(image),
        image.width() as u32,
        image.height() as u32,
        ColorType::Rgb8,
    )
}

pub fn encode_rgb_linear_png(image: &RgbImage) -> Result<Vec<u8>> {
    encode_png_to_memory(
        &encode_rgb_linear(image),
        image.width() as u32,
        image.height() as u32,
        ColorType::Rgb8,
    )
}

pub fn encode_gray_linear_png(image: &FloatImage) -> Result<Vec<u8>> {
    encode_png_to_memory(
        &encode_gray_linear(image),
        image.width() as u32,
        image.height() as u32,
        ColorType::L8,
    )
}

pub fn encode_gray_linear16_png(image: &FloatImage) -> Result<Vec<u8>> {
    encode_png_to_memory(
        &encode_gray_linear16(image),
        image.width() as u32,
        image.height() as u32,
        ColorType::L16,
    )
}

pub fn save_rgb_linear(path: &Path, image: &RgbImage) -> Result<()> {
    let data = encode_rgb_linear(image);
    encode_png(
        path,
        &data,
        image.width() as u32,
        image.height() as u32,
        ColorType::Rgb8,
    )
}

pub fn save_gray_linear(path: &Path, image: &FloatImage) -> Result<()> {
    let data = encode_gray_linear(image);
    encode_png(
        path,
        &data,
        image.width() as u32,
        image.height() as u32,
        ColorType::L8,
    )
}

pub fn save_gray_linear16(path: &Path, image: &FloatImage) -> Result<()> {
    let data = encode_gray_linear16(image);
    encode_png(
        path,
        &data,
        image.width() as u32,
        image.height() as u32,
        ColorType::L16,
    )
}

pub fn save_json_pretty<T: serde::Serialize>(path: &Path, value: &T) -> Result<()> {
    let file = std::fs::File::create(path)?;
    serde_json::to_writer_pretty(file, value)
        .map_err(|err| TexturePortalError::InvalidInput(format!("metadata encode failed: {err}")))
}

pub fn ensure_output_dir(path: &Path) -> Result<()> {
    if path.as_os_str().is_empty() {
        return Err(TexturePortalError::InvalidInput(
            "output_dir is empty".into(),
        ));
    }
    std::fs::create_dir_all(path)?;
    Ok(())
}

fn encode_png(path: &Path, data: &[u8], width: u32, height: u32, color: ColorType) -> Result<()> {
    let file = std::fs::File::create(path)?;
    let encoder = PngEncoder::new_with_quality(file, CompressionType::Fast, FilterType::NoFilter);
    encoder.write_image(data, width, height, color.into())?;
    Ok(())
}

fn encode_png_to_memory(data: &[u8], width: u32, height: u32, color: ColorType) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    {
        let encoder =
            PngEncoder::new_with_quality(&mut bytes, CompressionType::Fast, FilterType::NoFilter);
        encoder.write_image(data, width, height, color.into())?;
    }
    Ok(bytes)
}

fn rgb8_to_linear(image: &image::RgbImage) -> RgbImage {
    let width = image.width() as usize;
    let height = image.height() as usize;
    let src = image.as_raw();
    let lut = srgb_to_linear_lut();
    let mut out = RgbImage::new(width, height, [0.0, 0.0, 0.0]);
    out.data_mut()
        .par_chunks_mut(width * 3)
        .enumerate()
        .for_each(|(y, row)| {
            let src_row = &src[y * width * 3..(y + 1) * width * 3];
            for x in 0..width {
                let idx = x * 3;
                row[idx] = lut[src_row[idx] as usize];
                row[idx + 1] = lut[src_row[idx + 1] as usize];
                row[idx + 2] = lut[src_row[idx + 2] as usize];
            }
        });
    out
}

fn srgb_to_linear_lut() -> &'static [f32; 256] {
    static LUT: OnceLock<[f32; 256]> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut table = [0.0f32; 256];
        for (i, value) in table.iter_mut().enumerate() {
            *value = srgb_to_linear(i as f32 / 255.0);
        }
        table
    })
}

fn encode_rgb_srgb(image: &RgbImage) -> Vec<u8> {
    let width = image.width();
    let height = image.height();
    let src = image.data();
    let mut out = vec![0u8; width * height * 3];
    out.par_chunks_mut(width * 3)
        .enumerate()
        .for_each(|(y, row)| {
            let src_row = &src[y * width * 3..(y + 1) * width * 3];
            for x in 0..width {
                let idx = x * 3;
                row[idx] = (clamp01(linear_to_srgb(src_row[idx])) * 255.0).round() as u8;
                row[idx + 1] = (clamp01(linear_to_srgb(src_row[idx + 1])) * 255.0).round() as u8;
                row[idx + 2] = (clamp01(linear_to_srgb(src_row[idx + 2])) * 255.0).round() as u8;
            }
        });
    out
}

fn encode_rgb_linear(image: &RgbImage) -> Vec<u8> {
    let width = image.width();
    let height = image.height();
    let src = image.data();
    let mut out = vec![0u8; width * height * 3];
    out.par_chunks_mut(width * 3)
        .enumerate()
        .for_each(|(y, row)| {
            let src_row = &src[y * width * 3..(y + 1) * width * 3];
            for x in 0..width {
                let idx = x * 3;
                row[idx] = (clamp01(src_row[idx]) * 255.0).round() as u8;
                row[idx + 1] = (clamp01(src_row[idx + 1]) * 255.0).round() as u8;
                row[idx + 2] = (clamp01(src_row[idx + 2]) * 255.0).round() as u8;
            }
        });
    out
}

fn encode_gray_linear(image: &FloatImage) -> Vec<u8> {
    let width = image.width();
    let height = image.height();
    let src = image.data();
    let mut out = vec![0u8; width * height];
    out.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
        let src_row = &src[y * width..(y + 1) * width];
        for x in 0..width {
            row[x] = (clamp01(src_row[x]) * 255.0).round() as u8;
        }
    });
    out
}

fn encode_gray_linear16(image: &FloatImage) -> Vec<u8> {
    let width = image.width();
    let height = image.height();
    let src = image.data();
    let mut out = vec![0u8; width * height * 2];
    out.par_chunks_mut(width * 2)
        .enumerate()
        .for_each(|(y, row)| {
            let src_row = &src[y * width..(y + 1) * width];
            for x in 0..width {
                let value = (clamp01(src_row[x]) * 65535.0).round() as u16;
                let bytes = value.to_ne_bytes();
                let idx = x * 2;
                row[idx] = bytes[0];
                row[idx + 1] = bytes[1];
            }
        });
    out
}
