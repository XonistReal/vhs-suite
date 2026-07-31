use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Image,
    Video,
}

const IMAGE_EXTS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "tif", "avif",
];

const VIDEO_EXTS: &[&str] = &[
    "mp4", "mkv", "mov", "avi", "webm", "wmv", "m4v", "mpg", "mpeg", "ts", "m2ts",
];

pub fn extension_lower(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
}

pub fn detect_kind(path: &Path) -> Option<MediaKind> {
    let ext = extension_lower(path)?;
    if IMAGE_EXTS.contains(&ext.as_str()) {
        Some(MediaKind::Image)
    } else if VIDEO_EXTS.contains(&ext.as_str()) {
        Some(MediaKind::Video)
    } else {
        None
    }
}

pub fn output_extension(requested: &str, input_path: &Path, kind: MediaKind) -> String {
    let requested = requested.trim().to_ascii_lowercase();
    if requested != "auto" && !requested.is_empty() {
        return requested.trim_start_matches('.').to_string();
    }
    extension_lower(input_path).unwrap_or_else(|| match kind {
        MediaKind::Image => "jpg".to_string(),
        MediaKind::Video => "mp4".to_string(),
    })
}

pub fn image_output_formats() -> Vec<&'static str> {
    vec!["auto", "jpg", "png", "webp", "gif", "bmp", "tiff"]
}

pub fn video_output_formats() -> Vec<&'static str> {
    vec!["auto", "mp4", "webm", "mkv", "mov"]
}
