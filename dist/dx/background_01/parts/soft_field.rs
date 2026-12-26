const FALLOFF: [f64; 5] = [1.0, 0.85, 0.5, 0.15, 0.0];

const QUARTER: usize = 25;

fn stop_of(strength: f64, share: f64, index: usize) -> String {
    let exact = strength * share;
    let scaled = (exact * 100.0).round();
    let percent = scaled / 100.0;
    let position = index * QUARTER;
    format!("color-mix(in oklab, currentColor {percent}%, transparent) {position}%")
}

pub fn soft_field_of(shape: &str, strength: f64) -> String {
    let stops: Vec<String> = FALLOFF
        .iter()
        .enumerate()
        .map(|(index, share)| stop_of(strength, *share, index))
        .collect();
    let ramp = stops.join(", ");
    format!("radial-gradient({shape}, {ramp})")
}
