//! Rounding a value written into a style.

/// Two engines can disagree on the last digit of a sine, and a frame
/// writes many positions: a value written into a style is rounded to the
/// hundredth, as JavaScript's `Math.round` does, so the server and the
/// browser print the same text and the style stays short.
pub fn hundredths_of(value: f64) -> f64 {
    let scaled = value * 100.0;
    let hundredths = (scaled + 0.5).floor();
    hundredths / 100.0
}

/// `hundredthsOf`, as page JavaScript a scene body declares before it
/// uses it.
pub const ROUNDED_JS: &str = r#"
function hundredthsOf(value) {
  const hundredths = Math.round(value * 100);
  return hundredths / 100;
}
"#;
