use image::{DynamicImage, ImageReader, Rgb, RgbImage};
use std::io::Cursor;
use std::sync::OnceLock;

use super::settings::ColorCorrection;

/// Embedded CRT phosphor mask from `public/RGB.png` (R|G|B vertical triad).
static RGB_MASK_BYTES: &[u8] = include_bytes!("../../../public/RGB.png");

static RGB_MASK: OnceLock<RgbImage> = OnceLock::new();

fn rgb_mask() -> &'static RgbImage {
    RGB_MASK.get_or_init(|| {
        let reader = ImageReader::new(Cursor::new(RGB_MASK_BYTES))
            .with_guessed_format()
            .expect("RGB mask format")
            .decode()
            .expect("decode RGB mask");
        reader.to_rgb8()
    })
}

/// Mirror-repeat index into `[0, size)`.
#[inline]
fn mirror_index(i: i32, size: i32) -> usize {
    if size <= 1 {
        return 0;
    }
    let period = size * 2;
    let mut m = i.rem_euclid(period);
    if m >= size {
        m = period - 1 - m;
    }
    m as usize
}

/// Sample the CRT mask with mirrored tiling.
/// `tile_px` = width of **one full RGB.png tile** in image pixels.
/// Smaller tile_px → denser / tinier phosphor triads (CRT look).
#[inline]
fn sample_mask(mask: &RgbImage, x: u32, y: u32, tile_px: f32) -> Rgb<u8> {
    let tile = tile_px.max(0.05);
    // Map image pixels → mask UV so one tile_px equals one full mask width/height.
    let u = x as f32 / tile;
    let v = y as f32 / tile;
    let mx = (u * mask.width() as f32).floor() as i32;
    let my = (v * mask.height() as f32).floor() as i32;
    let sx = mirror_index(mx, mask.width() as i32);
    let sy = mirror_index(my, mask.height() as i32);
    *mask.get_pixel(sx as u32, sy as u32)
}

/// Separate RGB × Multiply RGB × Combine RGB.
pub fn apply_crt_mask(img: &DynamicImage, cc: &ColorCorrection) -> DynamicImage {
    if !cc.crt_mask_enabled || cc.crt_mask_strength < 0.001 {
        return img.clone();
    }

    let mask = rgb_mask();
    let rgb = img.to_rgb8();
    let strength = cc.crt_mask_strength.clamp(0.0, 1.0);
    // crt_mask_scale = triad tile size in pixels (smaller = finer CRT)
    let tile_px = cc.crt_mask_scale.max(0.05);

    let mut out = RgbImage::new(rgb.width(), rgb.height());
    for (x, y, pixel) in rgb.enumerate_pixels() {
        let m = sample_mask(mask, x, y, tile_px);
        let mr = pixel[0] as f32 * (m[0] as f32 / 255.0);
        let mg = pixel[1] as f32 * (m[1] as f32 / 255.0);
        let mb = pixel[2] as f32 * (m[2] as f32 / 255.0);

        let r = pixel[0] as f32 * (1.0 - strength) + mr * strength;
        let g = pixel[1] as f32 * (1.0 - strength) + mg * strength;
        let b = pixel[2] as f32 * (1.0 - strength) + mb * strength;

        out.put_pixel(
            x,
            y,
            Rgb([
                r.round().clamp(0.0, 255.0) as u8,
                g.round().clamp(0.0, 255.0) as u8,
                b.round().clamp(0.0, 255.0) as u8,
            ]),
        );
    }

    DynamicImage::ImageRgb8(out)
}
