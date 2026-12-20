/// A fall from full to nothing with no visible edge: the share of the
/// strength left at each quarter of the way out.
const FALLOFF: [f64; 5] = [1.0, 0.85, 0.5, 0.15, 0.0];

const QUARTER: usize = 25;

fn stop_of(strength: f64, share: f64, index: usize) -> String {
    let exact = strength * share;
    let scaled = (exact * 100.0).round();
    let percent = scaled / 100.0;
    let position = index * QUARTER;
    format!("color-mix(in oklab, currentColor {percent}%, transparent) {position}%")
}

/// A radial gradient of the current colour that fades to nothing with a
/// soft edge, as a blur would draw it, without a filter. `shape` is the
/// shape and the place of the gradient, `strength` the per cent of the
/// colour at its heart.
pub fn soft_field_of(shape: &str, strength: f64) -> String {
    let stops: Vec<String> = FALLOFF
        .iter()
        .enumerate()
        .map(|(index, share)| stop_of(strength, *share, index))
        .collect();
    let ramp = stops.join(", ");
    format!("radial-gradient({shape}, {ramp})")
}
