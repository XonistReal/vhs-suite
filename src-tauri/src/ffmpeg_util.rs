use std::io::Read;
use std::path::Path;

use ffmpeg_sidecar::command::FfmpegCommand;

pub fn path_str(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn ensure_ffmpeg() -> Result<(), String> {
    ffmpeg_sidecar::download::auto_download().map_err(|e| e.to_string())
}

pub fn run_ffmpeg(cmd: &mut FfmpegCommand) -> Result<String, String> {
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("FFmpeg failed to start: {e}"))?;
    let mut stderr = String::new();
    if let Some(mut err) = child.take_stderr() {
        let _ = err.read_to_string(&mut stderr);
    }
    let status = child
        .wait()
        .map_err(|e| format!("FFmpeg wait failed: {e}"))?;
    if !status.success() {
        return Err(if stderr.trim().is_empty() {
            "FFmpeg exited with an error.".to_string()
        } else {
            stderr
        });
    }
    Ok(stderr)
}

/// Probe a media file; returns stderr from `ffmpeg -i` (contains Duration and stream info).
pub fn probe_media(input: &Path) -> Result<String, String> {
    ensure_ffmpeg()?;
    let mut cmd = FfmpegCommand::new();
    cmd.hide_banner();
    cmd.input(path_str(input));
    cmd.format("null");
    cmd.output("-");
    run_ffmpeg(&mut cmd)
}

pub fn parse_duration_secs(text: &str) -> Option<f64> {
    for line in text.lines() {
        if let Some(rest) = line.split("Duration:").nth(1) {
            let time = rest.trim().split(',').next()?.trim();
            return parse_timecode_secs(time);
        }
    }
    None
}

fn parse_timecode_secs(time: &str) -> Option<f64> {
    let parts: Vec<&str> = time.split(':').collect();
    match parts.len() {
        3 => {
            let h: f64 = parts[0].parse().ok()?;
            let m: f64 = parts[1].parse().ok()?;
            let s: f64 = parts[2].parse().ok()?;
            Some(h * 3600.0 + m * 60.0 + s)
        }
        2 => {
            let m: f64 = parts[0].parse().ok()?;
            let s: f64 = parts[1].parse().ok()?;
            Some(m * 60.0 + s)
        }
        _ => None,
    }
}

pub fn parse_fps(text: &str) -> Option<f32> {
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
        }
    }
    None
}

pub fn has_audio_stream(text: &str) -> bool {
    text.lines().any(|line| line.contains("Audio:"))
}

/// Extract a single frame to `output` png at `seek_secs` (input-side seek).
pub fn extract_frame_png(input: &Path, output: &Path, seek_secs: f64) -> Result<(), String> {
    ensure_ffmpeg()?;

    let seek = format!("{seek_secs:.3}");
    let mut cmd = FfmpegCommand::new();
    cmd.overwrite();
    cmd.hide_banner();
    cmd.arg("-ss").arg(&seek);
    cmd.input(path_str(input));
    cmd.arg("-frames:v").arg("1");
    cmd.arg("-an");
    cmd.arg("-vf").arg("scale=720:480:flags=bilinear");
    cmd.arg("-update").arg("1");
    cmd.output(path_str(output));

    run_ffmpeg(&mut cmd).map(|_| ())
}
