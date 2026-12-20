pub const HATCH_STRENGTH: f64 = 45.0;

pub fn hatch_of(color: &str, strength: f64) -> String {
    let stripe = format!("color-mix(in oklab, {color} {strength}%, transparent)");
    format!("repeating-linear-gradient(135deg, {stripe} 0 1.5px, transparent 1.5px 5px)")
}
