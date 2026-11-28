//! A hatched fill, as ndekoui's `hatchOf`: thin diagonal stripes of a
//! color, for a share that is planned or held rather than spent.

/// How strong the stripes are when the caller names no strength, in
/// percent of the color.
pub const HATCH_STRENGTH: f64 = 45.0;

/// The CSS background of stripes of `color` at `strength` percent, every
/// 5 pixels on a 135 degree slant.
pub fn hatch_of(color: &str, strength: f64) -> String {
    let stripe = format!("color-mix(in oklab, {color} {strength}%, transparent)");
    format!("repeating-linear-gradient(135deg, {stripe} 0 1.5px, transparent 1.5px 5px)")
}
