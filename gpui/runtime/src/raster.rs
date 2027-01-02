//! Reads the pixels of a drawing, for the scenes that build a word or a mark out of small pieces.

use gpui::{App, DevicePixels, SvgSize, SvgTextFont, size};

/// A family that the drawings of the runtime know on every system. A browser only has the fonts
/// of the app, which its asset source hands to the drawings.
#[cfg(not(target_family = "wasm"))]
pub const DRAWN_FAMILY: &str = "Helvetica Neue, Helvetica, Arial, sans-serif";
#[cfg(target_family = "wasm")]
pub const DRAWN_FAMILY: &str = crate::theme::FONT;

const CHANNELS: usize = 4;

const ALPHA: usize = 3;

/// The opacity of each pixel of an svg drawing, row by row. Nothing when it cannot be read.
pub fn alphas_of(drawing: &str, width: usize, height: usize, cx: &App) -> Option<Vec<u8>> {
    let is_empty = width == 0 || height == 0;
    if is_empty {
        return None;
    }
    let renderer = cx.svg_renderer();
    let parsed = renderer.parse_svg(drawing.as_bytes()).ok()?;
    let room = size(DevicePixels(width as i32), DevicePixels(height as i32));
    let image = renderer
        .render_parsed(&parsed, SvgSize::ExactSize(room))
        .ok()?;
    let pixels = image.as_bytes(0)?;
    let (pixels, _) = pixels.as_chunks::<CHANNELS>();
    let alphas = pixels.iter().map(|pixel| pixel[ALPHA]);
    Some(alphas.collect())
}

/// The font size of `tallest`, or the smaller one that keeps the text within `widest`.
pub fn fitted_font_size(text: &str, weight: &str, tallest: f64, widest: f64, cx: &App) -> f64 {
    let font = SvgTextFont {
        family: DRAWN_FAMILY,
        size: tallest as f32,
        weight,
        style: "normal",
    };
    let measured = cx.svg_renderer().measure_text_width(text, &font);
    let width = measured.map_or(1.0, f64::from).max(1.0);
    let share = widest / width;
    tallest * share.min(1.0)
}
