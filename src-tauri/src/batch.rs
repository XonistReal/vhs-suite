use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use ffmpeg_sidecar::command::FfmpegCommand;
use image::ImageReader;
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use thiserror::Error;

use crate::compress::{quality_to_crf, CompressionSettings, CompressError};
use crate::media::{detect_kind, output_extension, MediaKind};
use crate::vhs::{
    all_presets, apply_color_correction, apply_crt_mask, apply_vhs_to_image, build_filter_complex,
    resolve_effect, AudioVhsSettings, ColorCorrection, VhsEditSettings,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetInfo {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchItemProgress {
    pub index: usize,
    pub file_name: String,
    pub status: ItemStatus,
    pub message: Option<String>,
    pub output_path: Option<String>,
    pub output_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemStatus {
    Pending,
    Processing,
    Done,
    Error,
    Skipped,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchSettings {
    pub files: Vec<String>,
    pub output_dir: Option<String>,
    pub output_format: String,
    pub compression: CompressionSettings,
    pub vhs_preset: String,
    pub apply_vhs: bool,
    pub vhs_settings: VhsEditSettings,
    /// Full NTSC-RS preset JSON (version 1). Preferred over simplified edit mapping.
    pub ntsc_json: Option<String>,
    pub color_correction: ColorCorrection,
    #[serde(default)]
    pub audio_vhs: AudioVhsSettings,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchProgressEvent {
    pub overall_percent: f32,
    pub current_index: usize,
    pub total: usize,
    pub item: BatchItemProgress,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchCompleteEvent {
    pub succeeded: usize,
    pub failed: usize,
    pub elapsed_ms: u64,
}

#[derive(Error, Debug)]
enum BatchError {
    #[error("{0}")]
    Msg(String),
    #[error(transparent)]
    Compress(#[from] CompressError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Image(#[from] image::ImageError),
}

impl From<BatchError> for String {
    fn from(e: BatchError) -> String {
        e.to_string()
    }
}

pub struct BatchController {
    cancel: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
}

impl BatchController {
    pub fn new() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    pub fn start(&self, app: AppHandle, settings: BatchSettings) -> Result<(), String> {
        if self.running.load(Ordering::SeqCst) {
            return Err("A batch is already running.".to_string());
        }
        if settings.files.is_empty() {
            return Err("No files selected.".to_string());
        }

        self.cancel.store(false, Ordering::SeqCst);
        self.running.store(true, Ordering::SeqCst);

        let cancel = Arc::clone(&self.cancel);
        let running = Arc::clone(&self.running);

        thread::spawn(move || {
            let started = Instant::now();
            let total = settings.files.len();
            let mut succeeded = 0usize;
            let mut failed = 0usize;

            for (index, file) in settings.files.iter().enumerate() {
                if cancel.load(Ordering::SeqCst) {
                    let _ = app.emit(
                        "batch-cancelled",
                        BatchCompleteEvent {
                            succeeded,
                            failed,
                            elapsed_ms: started.elapsed().as_millis() as u64,
                        },
                    );
                    running.store(false, Ordering::SeqCst);
                    return;
                }

                let input = PathBuf::from(file);
                let file_name = input
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
                    .to_string();

                emit_progress(
                    &app,
                    index,
                    total,
                    BatchItemProgress {
                        index,
                        file_name: file_name.clone(),
                        status: ItemStatus::Processing,
                        message: Some("Processing…".to_string()),
                        output_path: None,
                        output_bytes: None,
                    },
                    started.elapsed().as_millis() as u64,
                );

                match process_one(&settings, &input, index) {
                    Ok((out_path, bytes)) => {
                        succeeded += 1;
                        emit_progress(
                            &app,
                            index,
                            total,
                            BatchItemProgress {
                                index,
                                file_name,
                                status: ItemStatus::Done,
                                message: None,
                                output_path: Some(out_path.display().to_string()),
                                output_bytes: Some(bytes),
                            },
                            started.elapsed().as_millis() as u64,
                        );
                    }
                    Err(e) => {
                        failed += 1;
                        emit_progress(
                            &app,
                            index,
                            total,
                            BatchItemProgress {
                                index,
                                file_name,
                                status: ItemStatus::Error,
                                message: Some(e),
                                output_path: None,
                                output_bytes: None,
                            },
                            started.elapsed().as_millis() as u64,
                        );
                    }
                }
            }

            let _ = app.emit(
                "batch-complete",
                BatchCompleteEvent {
                    succeeded,
                    failed,
                    elapsed_ms: started.elapsed().as_millis() as u64,
                },
            );
            running.store(false, Ordering::SeqCst);
        });

        Ok(())
    }
}

fn emit_progress(
    app: &AppHandle,
    index: usize,
    total: usize,
    item: BatchItemProgress,
    elapsed_ms: u64,
) {
    let overall = if total == 0 {
        0.0
    } else {
        ((index as f32 + if matches!(item.status, ItemStatus::Done | ItemStatus::Error) {
            1.0
        } else {
            0.5
        }) / total as f32)
            * 100.0
    };
    let _ = app.emit(
        "batch-progress",
        BatchProgressEvent {
            overall_percent: overall.min(100.0),
            current_index: index,
            total,
            item,
            elapsed_ms,
        },
    );
}

fn build_output_path(
    input: &Path,
    settings: &BatchSettings,
    kind: MediaKind,
) -> PathBuf {
    let ext = output_extension(&settings.output_format, input, kind);
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let suffix = if settings.apply_vhs && settings.vhs_preset != "none" {
        format!("_{}", settings.vhs_preset)
    } else {
        "_processed".to_string()
    };
    let file_name = format!("{stem}{suffix}.{ext}");

    if let Some(dir) = &settings.output_dir {
        PathBuf::from(dir).join(file_name)
    } else {
        input
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(file_name)
    }
}

fn path_str(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// NTSC-friendly fractional frame rates for FFmpeg.
fn fps_expr(fps: f32) -> String {
    if (fps - 29.97).abs() < 0.02 || (fps - 30.0).abs() < 0.02 {
        "30000/1001".to_string()
    } else if (fps - 23.976).abs() < 0.02 || (fps - 24.0).abs() < 0.02 {
        "24000/1001".to_string()
    } else if (fps - 59.94).abs() < 0.02 || (fps - 60.0).abs() < 0.02 {
        "60000/1001".to_string()
    } else if (fps - fps.round()).abs() < 0.01 {
        format!("{}", fps.round() as u32)
    } else {
        format!("{fps:.3}")
    }
}

struct VideoProbe {
    fps: f32,
    fps_expr: String,
    has_audio: bool,
}

fn probe_video(input: &Path) -> Result<VideoProbe, BatchError> {
    ensure_ffmpeg()?;
    let mut cmd = FfmpegCommand::new();
    cmd.hide_banner();
    cmd.input(path_str(input));
    cmd.format("null");
    cmd.output("-");

    let mut child = cmd
        .spawn()
        .map_err(|e| BatchError::Msg(format!("FFmpeg probe failed: {e}")))?;
    let mut stderr = String::new();
    if let Some(mut err) = child.take_stderr() {
        use std::io::Read;
        let _ = err.read_to_string(&mut stderr);
    }
    let _ = child.wait();

    let fps = parse_fps_from_ffmpeg(&stderr).unwrap_or(30000.0 / 1001.0);
    let has_audio = stderr.lines().any(|line| line.contains("Audio:"));

    Ok(VideoProbe {
        fps_expr: fps_expr(fps),
        fps,
        has_audio,
    })
}

fn apply_video_encoder(
    cmd: &mut FfmpegCommand,
    vcodec: &str,
    crf: u8,
    ext: &str,
    compression: &CompressionSettings,
) {
    cmd.codec_video(vcodec);
    match compression.mode {
        crate::compress::CompressionMode::Quality => {
            cmd.crf(crf as u32);
        }
        crate::compress::CompressionMode::TargetSize => {
            let target_k = compression.target_size_kb.unwrap_or(2048).max(64);
            cmd.arg("-b:v").arg(format!("{}k", target_k / 2));
        }
    }
    // yuv420p is required for broad MP4/H.264 player compatibility.
    cmd.pix_fmt("yuv420p");
    if vcodec == "libx264" {
        cmd.arg("-preset").arg("medium");
        cmd.arg("-profile:v").arg("main");
        cmd.arg("-level").arg("3.1");
        if ext == "mp4" || ext == "mov" {
            cmd.arg("-tag:v").arg("avc1");
        }
    } else if vcodec == "libvpx-vp9" {
        cmd.arg("-row-mt").arg("1");
    }
}

fn apply_muxer_flags(cmd: &mut FfmpegCommand, ext: &str) {
    match ext {
        "mp4" | "mov" => {
            cmd.arg("-movflags").arg("+faststart");
        }
        "webm" => {
            cmd.format("webm");
        }
        "mkv" => {
            cmd.format("matroska");
        }
        _ => {}
    }
}

fn apply_audio_codec(cmd: &mut FfmpegCommand) {
    cmd.codec_audio("aac");
    cmd.arg("-b:a").arg("192k");
    cmd.arg("-ar").arg("48000");
    cmd.arg("-ac").arg("2");
}

/// Apply optional VHS audio degradation then AAC encode.
/// `audio_in` is the filter_complex input label, e.g. `0:a:0` or `1:a:0`.
/// When degradation is on, maps `[aout]`; otherwise maps `audio_in` as a stream.
fn apply_audio_pipeline(
    cmd: &mut FfmpegCommand,
    audio: &AudioVhsSettings,
    audio_in: &str,
) {
    if let Some(fc) = build_filter_complex(audio, audio_in) {
        cmd.arg("-filter_complex").arg(&fc);
        cmd.arg("-map").arg("[aout]");
    } else {
        cmd.arg("-map").arg(audio_in);
    }
    apply_audio_codec(cmd);
}

fn process_one(
    settings: &BatchSettings,
    input: &Path,
    frame_seed: usize,
) -> Result<(PathBuf, u64), String> {
    let kind = detect_kind(input).ok_or_else(|| {
        format!(
            "Unsupported file type: {}",
            input.display()
        )
    })?;

    let output = build_output_path(input, settings, kind);
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    match kind {
        MediaKind::Image => process_image(settings, input, &output, frame_seed).map_err(|e| e.to_string()),
        MediaKind::Video => process_video(settings, input, &output, frame_seed).map_err(|e| e.to_string()),
    }
}

fn process_image(
    settings: &BatchSettings,
    input: &Path,
    output: &Path,
    frame_seed: usize,
) -> Result<(PathBuf, u64), BatchError> {
    let reader = ImageReader::open(input)?.with_guessed_format()?;
    let img = reader.decode()?;
    let processed = apply_effects(&img, settings, frame_seed);

    let ext = output
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("jpg")
        .to_ascii_lowercase();

    let bytes = crate::compress::save_image(&processed, output, &ext, &settings.compression)?;
    Ok((output.to_path_buf(), bytes))
}

fn apply_effects(img: &image::DynamicImage, settings: &BatchSettings, frame: usize) -> image::DynamicImage {
    let mut out = apply_color_correction(img, &settings.color_correction);
    if settings.apply_vhs && settings.vhs_preset != "none" {
        if let Ok(effect) = resolve_effect(settings.ntsc_json.as_deref(), &settings.vhs_settings) {
            out = apply_vhs_to_image(&out, &effect, frame);
        }
    }
    // CRT RGB phosphor mask last — screen subpixel multiply
    out = apply_crt_mask(&out, &settings.color_correction);
    out
}

fn ensure_ffmpeg() -> Result<(), BatchError> {
    ffmpeg_sidecar::download::auto_download()
        .map_err(|e| BatchError::Msg(format!("FFmpeg setup failed: {e}")))?;
    Ok(())
}

fn run_ffmpeg(cmd: &mut FfmpegCommand) -> Result<(), BatchError> {
    let mut child = cmd
        .spawn()
        .map_err(|e| BatchError::Msg(format!("FFmpeg failed to start: {e}")))?;
    let mut stderr = String::new();
    if let Some(mut err) = child.take_stderr() {
        use std::io::Read;
        let _ = err.read_to_string(&mut stderr);
    }
    let status = child
        .wait()
        .map_err(|e| BatchError::Msg(format!("FFmpeg wait failed: {e}")))?;
    if !status.success() {
        return Err(BatchError::Msg(format!(
            "FFmpeg error: {}",
            if stderr.is_empty() {
                "process exited with failure".to_string()
            } else {
                stderr
            }
        )));
    }
    Ok(())
}

fn parse_fps_from_ffmpeg(text: &str) -> Option<f32> {
    for line in text.lines() {
        if line.contains("Video:") {
            if let Some(fps_part) = line.split(',').find(|p| p.contains("fps")) {
                let num: String = fps_part
                    .chars()
                    .filter(|c| c.is_ascii_digit() || *c == '.')
                    .collect();
                if let Ok(fps) = num.parse::<f32>() {
                    if fps > 0.0 {
                        return Some(fps);
                    }
                }
            }
            if let Some(tbc) = line.split(',').find(|p| p.contains(" tbc")) {
                if let Some(rate) = tbc.split_whitespace().next() {
                    if rate.contains('/') {
                        let parts: Vec<&str> = rate.split('/').collect();
                        if parts.len() == 2 {
                            let num: f32 = parts[0].parse().ok()?;
                            let den: f32 = parts[1].parse().ok()?;
                            if den > 0.0 {
                                return Some(num / den);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn process_video(
    settings: &BatchSettings,
    input: &Path,
    output: &Path,
    _frame_seed: usize,
) -> Result<(PathBuf, u64), BatchError> {
    ensure_ffmpeg()?;

    let ext = output
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("mp4")
        .to_ascii_lowercase();
    let (vcodec, _) = crate::compress::video_codec_for_ext(&ext);
    let crf = quality_to_crf(settings.compression.quality);

    let needs_frame_fx = (settings.apply_vhs && settings.vhs_preset != "none")
        || settings.color_correction.crt_mask_enabled
        || !settings.color_correction.is_identity();

    if needs_frame_fx {
        process_video_with_vhs(settings, input, output, vcodec, crf, &ext)
    } else {
        transcode_video(
            input,
            output,
            vcodec,
            crf,
            &settings.compression,
            &ext,
            &settings.audio_vhs,
        )
    }
}

fn transcode_video(
    input: &Path,
    output: &Path,
    vcodec: &str,
    crf: u8,
    compression: &CompressionSettings,
    ext: &str,
    audio: &AudioVhsSettings,
) -> Result<(PathBuf, u64), BatchError> {
    let probe = probe_video(input)?;
    let mut cmd = FfmpegCommand::new();
    cmd.overwrite();
    cmd.input(path_str(input));
    cmd.arg("-map").arg("0:v:0");
    if probe.has_audio {
        apply_audio_pipeline(&mut cmd, audio, "0:a:0");
    } else {
        cmd.arg("-an");
    }
    apply_video_encoder(&mut cmd, vcodec, crf, ext, compression);
    apply_muxer_flags(&mut cmd, ext);
    cmd.output(path_str(output));

    run_ffmpeg(&mut cmd)?;

    let bytes = fs::metadata(output)?.len();
    Ok((output.to_path_buf(), bytes))
}

fn process_video_with_vhs(
    settings: &BatchSettings,
    input: &Path,
    output: &Path,
    vcodec: &str,
    crf: u8,
    ext: &str,
) -> Result<(PathBuf, u64), BatchError> {
    // Validate VHS settings early when VHS is on
    if settings.apply_vhs && settings.vhs_preset != "none" {
        let _ = resolve_effect(settings.ntsc_json.as_deref(), &settings.vhs_settings)
            .map_err(BatchError::Msg)?;
    }

    let temp = tempfile::tempdir()?;
    let raw_dir = temp.path().join("raw");
    let fx_dir = temp.path().join("fx");
    fs::create_dir_all(&raw_dir)?;
    fs::create_dir_all(&fx_dir)?;

    let probe = probe_video(input)?;
    let raw_pattern = path_str(&raw_dir.join("frame_%06d.png"));

    // Extract every source frame once (no forced CFR re-timing).
    let mut extract = FfmpegCommand::new();
    extract.overwrite();
    extract.input(path_str(input));
    extract
        .arg("-vf")
        .arg("scale=720:480:flags=bilinear,format=rgb24");
    extract.arg("-vsync").arg("0");
    extract.output(&raw_pattern);
    run_ffmpeg(&mut extract)?;

    let mut frames: Vec<PathBuf> = fs::read_dir(&raw_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("png"))
        .collect();
    frames.sort();

    if frames.is_empty() {
        return Err(BatchError::Msg(
            "VHS processing failed: no frames extracted from video.".to_string(),
        ));
    }

    for (i, frame_path) in frames.iter().enumerate() {
        let reader = ImageReader::open(frame_path)?.with_guessed_format()?;
        let img = reader.decode()?;
        let processed = apply_effects(&img, settings, i);
        let out_frame = fx_dir.join(format!("frame_{:06}.png", i + 1));
        processed
            .to_rgb8()
            .save_with_format(&out_frame, image::ImageFormat::Png)?;
    }

    let frame_count = frames.len();
    let fx_pattern = path_str(&fx_dir.join("frame_%06d.png"));

    let mut encode = FfmpegCommand::new();
    encode.overwrite();
    // Explicit image2 demuxer + start_number for reliable PNG sequence reads on Windows.
    encode.format("image2");
    encode.arg("-framerate").arg(&probe.fps_expr);
    encode.arg("-start_number").arg("1");
    encode.input(&fx_pattern);
    encode.input(path_str(input));
    encode.arg("-map").arg("0:v:0");
    if probe.has_audio {
        apply_audio_pipeline(&mut encode, &settings.audio_vhs, "1:a:0");
    } else {
        encode.arg("-an");
    }
    encode.arg("-frames:v").arg(frame_count.to_string());
    encode.arg("-r").arg(&probe.fps_expr);
    encode.arg("-vsync").arg("cfr");
    encode.arg("-avoid_negative_ts").arg("make_zero");
    apply_video_encoder(&mut encode, vcodec, crf, ext, &settings.compression);
    apply_muxer_flags(&mut encode, ext);
    if probe.has_audio {
        encode.arg("-shortest");
    }
    encode.output(path_str(output));
    run_ffmpeg(&mut encode)?;

    let bytes = fs::metadata(output)?.len();
    Ok((output.to_path_buf(), bytes))
}

pub fn list_presets() -> Vec<PresetInfo> {
    all_presets()
        .into_iter()
        .map(|p| PresetInfo {
            id: p.id.to_string(),
            name: p.name.to_string(),
            description: p.description.to_string(),
        })
        .collect()
}

pub fn list_supported_extensions() -> Vec<String> {
    let mut exts = vec![
        "jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "tif",
        "mp4", "mkv", "mov", "avi", "webm", "wmv", "m4v", "mpg", "mpeg",
    ];
    exts.sort();
    exts.dedup();
    exts.into_iter().map(String::from).collect()
}
