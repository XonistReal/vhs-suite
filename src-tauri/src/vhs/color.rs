use image::{DynamicImage, Rgb, RgbImage};

use super::settings::ColorCorrection;

pub fn apply_color_correction(img: &DynamicImage, cc: &ColorCorrection) -> DynamicImage {
    if cc.is_identity() {
        return img.clone();
    }
    let mut rgb = img.to_rgb8();
    apply_color_correction_rgb(&mut rgb, cc);
    DynamicImage::ImageRgb8(rgb)
}

pub fn apply_color_correction_rgb(img: &mut RgbImage, cc: &ColorCorrection) {
    for pixel in img.pixels_mut() {
        *pixel = adjust_pixel(*pixel, cc);
    }
}

fn adjust_pixel(pixel: Rgb<u8>, cc: &ColorCorrection) -> Rgb<u8> {
    let mut r = pixel[0] as f32 / 255.0;
    let mut g = pixel[1] as f32 / 255.0;
    let mut b = pixel[2] as f32 / 255.0;

    // Brightness
    r += cc.brightness;
    g += cc.brightness;
    b += cc.brightness;

    // Contrast around midpoint
    r = (r - 0.5) * cc.contrast + 0.5;
    g = (g - 0.5) * cc.contrast + 0.5;
    b = (b - 0.5) * cc.contrast + 0.5;

    // Warmth (shift red/blue)
    r += cc.warmth * 0.12;
    b -= cc.warmth * 0.12;

    // Tint (green vs magenta)
    g += cc.tint * 0.08;
    r -= cc.tint * 0.04;
    b -= cc.tint * 0.04;

    // Saturation
    let luma = 0.299 * r + 0.587 * g + 0.114 * b;
    r = luma + (r - luma) * cc.saturation;
    g = luma + (g - luma) * cc.saturation;
    b = luma + (b - luma) * cc.saturation;

    // Gamma
    if cc.gamma != 1.0 {
        r = r.max(0.0).powf(1.0 / cc.gamma);
        g = g.max(0.0).powf(1.0 / cc.gamma);
        b = b.max(0.0).powf(1.0 / cc.gamma);
    }

    // Lift shadows / crush highlights for tape realism
    r = r * (1.0 - cc.faded_blacks * 0.15) + cc.faded_blacks * 0.04;
    g = g * (1.0 - cc.faded_blacks * 0.15) + cc.faded_blacks * 0.04;
    b = b * (1.0 - cc.faded_blacks * 0.15) + cc.faded_blacks * 0.04;

    Rgb([
        (r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (b.clamp(0.0, 1.0) * 255.0).round() as u8,
    ])
}
