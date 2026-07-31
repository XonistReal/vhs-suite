use image::{DynamicImage, RgbImage};
use ntsc_rs::{
    ctx::Context,
    settings::standard::NtscEffect,
    yiq_fielding::{
        BlitInfo, DeinterlaceMode, Rgb as NtscRgb, YiqView, pixel_bytes_for,
    },
};

const NTSC_WIDTH: u32 = 720;
const NTSC_HEIGHT: u32 = 480;

/// Downscale to NTSC SD, apply effect, optionally upscale back.
pub fn apply_vhs_to_image(img: &DynamicImage, effect: &NtscEffect, frame: usize) -> DynamicImage {
    let resized = img.resize_exact(NTSC_WIDTH, NTSC_HEIGHT, image::imageops::FilterType::Triangle);
    let rgb = resized.to_rgb8();
    let processed = apply_vhs_to_rgb_frame(&rgb, effect, frame);
    DynamicImage::ImageRgb8(processed)
}

pub fn apply_vhs_to_rgb_frame(img: &RgbImage, effect: &NtscEffect, frame_num: usize) -> RgbImage {
    let width = img.width() as usize;
    let height = img.height() as usize;
    let row_bytes = width * pixel_bytes_for::<NtscRgb, u8>();
    let src = img.as_raw().clone();

    let field = effect.use_field.to_yiq_field(frame_num);
    let scratch_len = YiqView::buf_length_for((width, height), field);
    let mut scratch = vec![0f32; scratch_len];
    let mut dest = vec![0u8; src.len()];
    let ctx = Context::new();

    let mut yiq = YiqView::from_parts(&mut scratch, (width, height), field);
    let blit = BlitInfo::from_full_frame(width, height, row_bytes);
    yiq.set_from_strided_buffer::<NtscRgb, u8, _>(&ctx, &src, blit, ());
    effect.apply_effect_to_yiq(&ctx, &mut yiq, frame_num, [1.0, 1.0]);
    yiq.write_to_strided_buffer::<NtscRgb, u8, _>(
        &ctx,
        &mut dest,
        blit,
        DeinterlaceMode::Bob,
        (),
    );

    RgbImage::from_raw(width as u32, height as u32, dest)
        .unwrap_or_else(|| img.clone())
}

/// Simulate CRT overscan by cropping ~5% from each edge.
pub fn apply_overscan_crop(img: RgbImage) -> RgbImage {
    let w = img.width();
    let h = img.height();
    let margin_x = (w as f32 * 0.05) as u32;
    let margin_y = (h as f32 * 0.05) as u32;
    let crop_w = w.saturating_sub(margin_x * 2).max(1);
    let crop_h = h.saturating_sub(margin_y * 2).max(1);
    image::imageops::crop_imm(&img, margin_x, margin_y, crop_w, crop_h).to_image()
}
