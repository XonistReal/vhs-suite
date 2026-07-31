use std::fs;
use std::io::Cursor;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ExtendedColorType, ImageFormat};
use thiserror::Error;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompressionMode {
    Quality,
    TargetSize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompressionSettings {
    pub mode: CompressionMode,
    /// 1–100, higher = better quality / larger file
    pub quality: u8,
    /// Target size in kilobytes when mode is TargetSize
    pub target_size_kb: Option<u64>,
}

impl Default for CompressionSettings {
    fn default() -> Self {
        Self {
            mode: CompressionMode::Quality,
            quality: 80,
            target_size_kb: Some(512),
        }
    }
}

#[derive(Error, Debug)]
pub enum CompressError {
    #[error("unsupported image format: {0}")]
    UnsupportedFormat(String),
    #[error("image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not reach target size")]
    TargetUnreachable,
}

pub fn quality_to_crf(quality: u8) -> u8 {
    let q = quality.clamp(1, 100) as f32;
    let crf = 51.0 - (q / 100.0) * 35.0;
    crf.round().clamp(0.0, 51.0) as u8
}

pub fn quality_to_jpeg_quality(quality: u8) -> u8 {
    quality.clamp(1, 100)
}

pub fn quality_to_webp_quality(quality: u8) -> f32 {
    quality.clamp(1, 100) as f32
}

fn format_from_ext(ext: &str) -> Option<ImageFormat> {
    match ext {
        "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
        "png" => Some(ImageFormat::Png),
        "webp" => Some(ImageFormat::WebP),
        "gif" => Some(ImageFormat::Gif),
        "bmp" => Some(ImageFormat::Bmp),
        "tiff" | "tif" => Some(ImageFormat::Tiff),
        _ => None,
    }
}

fn encode_image_to_buffer(img: &DynamicImage, ext: &str, quality: u8) -> Result<Vec<u8>, CompressError> {
    let mut buf = Vec::new();
    match ext {
        "jpg" | "jpeg" => {
            let rgb = img.to_rgb8();
            let mut cursor = Cursor::new(&mut buf);
            let mut enc = JpegEncoder::new_with_quality(&mut cursor, quality_to_jpeg_quality(quality));
            enc.encode(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )?;
        }
        "png" => {
            let compression = match quality {
                90..=100 => image::codecs::png::CompressionType::Best,
                70..=89 => image::codecs::png::CompressionType::Default,
                _ => image::codecs::png::CompressionType::Fast,
            };
            let filter = image::codecs::png::FilterType::Adaptive;
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)?;
            let _ = (compression, filter);
        }
        "webp" => {
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::WebP)?;
        }
        "gif" => {
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Gif)?;
        }
        "bmp" => {
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Bmp)?;
        }
        "tiff" | "tif" => {
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Tiff)?;
        }
        other => return Err(CompressError::UnsupportedFormat(other.to_string())),
    }
    Ok(buf)
}

pub fn save_image(
    img: &DynamicImage,
    output_path: &Path,
    ext: &str,
    settings: &CompressionSettings,
) -> Result<u64, CompressError> {
    if !format_from_ext(ext).is_some() {
        return Err(CompressError::UnsupportedFormat(ext.to_string()));
    }

    let bytes = match settings.mode {
        CompressionMode::Quality => {
            encode_image_to_buffer(img, ext, settings.quality)?
        }
        CompressionMode::TargetSize => {
            let target = settings
                .target_size_kb
                .unwrap_or(512)
                .saturating_mul(1024);
            encode_image_to_target(img, ext, target)?
        }
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, &bytes)?;
    Ok(bytes.len() as u64)
}

fn encode_image_to_target(
    img: &DynamicImage,
    ext: &str,
    target_bytes: u64,
) -> Result<Vec<u8>, CompressError> {
    if ext == "png" || ext == "gif" || ext == "bmp" || ext == "tiff" || ext == "tif" {
        let bytes = encode_image_to_buffer(img, ext, 80)?;
        if bytes.len() as u64 <= target_bytes {
            return Ok(bytes);
        }
        return Err(CompressError::TargetUnreachable);
    }

    let mut lo: u8 = 1;
    let mut hi: u8 = 100;
    let mut best = encode_image_to_buffer(img, ext, lo)?;

    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let candidate = encode_image_to_buffer(img, ext, mid)?;
        if (candidate.len() as u64) <= target_bytes {
            best = candidate;
            lo = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            hi = mid - 1;
        }
    }

    if (best.len() as u64) <= target_bytes {
        Ok(best)
    } else {
        Err(CompressError::TargetUnreachable)
    }
}

pub fn video_codec_for_ext(ext: &str) -> (&'static str, &'static str) {
    match ext {
        "webm" => ("libvpx-vp9", "webm"),
        "mkv" => ("libx264", "matroska"),
        "mov" => ("libx264", "mov"),
        _ => ("libx264", "mp4"),
    }
}
