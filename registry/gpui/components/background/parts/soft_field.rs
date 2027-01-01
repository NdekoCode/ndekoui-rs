use ndekoui_gpui::prelude::*;

const FALLOFF: [f32; 5] = [1.0, 0.85, 0.5, 0.15, 0.0];

const QUARTER: f32 = 0.25;

/// A light that fades out as light does, `strength` at its centre.
pub fn soft_field_of(ink: Hsla, strength: f32) -> RadialGradient {
    let stops: Vec<(Hsla, f32)> = FALLOFF
        .iter()
        .enumerate()
        .map(|(index, share)| {
            let color = ink.opacity(strength * share);
            let place = index as f32 * QUARTER;
            (color, place)
        })
        .collect();
    RadialGradient::new(stops)
}
