#![allow(dead_code, reason = "a project uses only some of them")]

use std::f32::consts::SQRT_2;

use gpui::{Background, Hsla, pattern_slash};
use ndekoui_gpui::theme::theme;

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_gpui::hatch::HATCH_STRENGTH;

const STRIPE: f32 = 1.5;

const GAP: f32 = 3.5;

const PERCENT: f32 = 100.0;

/// GPUI measures its stripes across the page, in the screen's own pixels, and a
/// hairline is one of those.
fn on_screen(width: f32) -> f32 {
    let pixels_per_point = 1.0 / f32::from(theme().hairline);
    width * SQRT_2 * pixels_per_point
}

pub fn hatch_of(color: Hsla, strength: f64) -> Background {
    let share = strength as f32 / PERCENT;
    let stripe = color.opacity(share);
    pattern_slash(stripe, on_screen(STRIPE), on_screen(GAP))
}
