use std::io::Cursor;
use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{DynamicImage, ImageFormat, ImageReader};

use super::color::apply_color_correction;
use super::crt::apply_crt_mask;
use super::processor::apply_vhs_to_image;
use super::settings::{ColorCorrection, VhsEditSettings};
use super::ntsc_json::resolve_effect;
use crate::ffmpeg_util::{extract_frame_png, parse_duration_secs, probe_media};
use crate::media::{MediaKind, detect_kind};

fn load_image_frame(input: &Path, frame_percent: f32) -> Result<DynamicImage, String> {
    let kind = detect_kind(input).ok_or_else(|| "Unsupported file type.".to_string())?;

    match kind {
        MediaKind::Image => {
            let reader = ImageReader::open(input).map_err(|e| e.to_string())?;
            reader.decode().map_err(|e| e.to_string())
        }
        MediaKind::Video => extract_video_frame(input, frame_percent),
    }
}

fn extract_video_frame(input: &Path, frame_percent: f32) -> Result<DynamicImage, String> {
    let probe = probe_media(input)?;
    let duration = parse_duration_secs(&probe).unwrap_or(0.0);
    let pct = frame_percent.clamp(0.0, 100.0) as f64;

    let seek_secs = if duration > 0.1 {
        // Stay slightly inside the file — seeking to exact end often fails.
        (duration * pct / 100.0).min((duration - 0.05).max(0.0))
    } else {
        0.0
    };

    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let out = temp.path().join("preview_frame.png");

    // Try requested position, then start of file as fallback.
    let attempts = [seek_secs, 0.0];
    let mut last_err = String::new();
    for seek in attempts {
        match extract_frame_png(input, &out, seek) {
            Ok(()) => {
                if out.exists() && out.metadata().map(|m| m.len()).unwrap_or(0) > 0 {
                    let reader = ImageReader::open(&out).map_err(|e| e.to_string())?;
                    return reader.decode().map_err(|e| e.to_string());
                }
                last_err = "FFmpeg produced an empty preview frame.".to_string();
            }
            Err(e) => last_err = e,
        }
    }

    Err(format!(
        "Could not extract preview frame from video. {last_err}"
    ))
}

pub fn generate_preview_png_base64(
    input: &Path,
    frame_percent: f32,
    apply_vhs: bool,
    vhs: &VhsEditSettings,
    color: &ColorCorrection,
    ntsc_json: Option<&str>,
) -> Result<String, String> {
    let mut img = load_image_frame(input, frame_percent)?;

    img = apply_color_correction(&img, color);

    if apply_vhs {
        let effect = resolve_effect(ntsc_json, vhs)?;
        img = apply_vhs_to_image(&img, &effect, (frame_percent * 10.0) as usize);
    }

    img = apply_crt_mask(&img, color);

    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
        .map_err(|e| e.to_string())?;

    Ok(format!("data:image/png;base64,{}", STANDARD.encode(&buf)))
}
