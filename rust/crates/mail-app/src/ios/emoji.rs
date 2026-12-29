//! Emoji in the colours of the system. egui finds them in the font of the phone
//! but cannot read its pictures, which have a format of Apple's own, and leaves
//! a gap in the text.

use egui::{
    ColorImage, FontPriority, GlyphBitmap, GlyphRasterizer, GlyphRasterizerRequest,
    RasterizedGlyph, has_emoji_presentation, vec2,
};

// `ios/Scene.m` implements it.
unsafe extern "C" {
    fn mail_emoji(
        text: *const u8,
        length: usize,
        size: f64,
        left: f64,
        base: f64,
        pixels: *mut u8,
        side: usize,
    ) -> f64;
}

/// It has to come before the fonts: they claim to have every emoji.
pub fn rasterizer() -> GlyphRasterizer {
    GlyphRasterizer::new("mail_app::ios::emoji", draw).with_priority(FontPriority::Highest)
}

fn draw(request: &GlyphRasterizerRequest<'_>) -> Option<RasterizedGlyph> {
    let emoji = request.cluster;
    if !has_emoji_presentation(emoji) {
        return None;
    }
    // Room for a picture that is larger than its font size, on every side.
    let size = request.font_size_px;
    let side = (2.0 * size).ceil() as usize;
    let (left, base) = ((size / 4.0).ceil(), (1.5 * size).ceil());
    let mut pixels = vec![0; side * side * 4];
    // SAFETY: both buffers outlive the call, and the second one has room for
    // the square.
    let advance = unsafe {
        mail_emoji(
            emoji.as_ptr(),
            emoji.len(),
            size.into(),
            left.into(),
            base.into(),
            pixels.as_mut_ptr(),
            side,
        )
    };
    (advance > 0.0).then(|| RasterizedGlyph {
        bitmap: GlyphBitmap {
            image: ColorImage::from_rgba_premultiplied([side, side], &pixels),
            offset_px: vec2(-left, -base),
            is_color: true,
        },
        advance_px: advance as f32,
    })
}
