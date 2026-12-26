pub fn hundredths_of(value: f64) -> f64 {
    let scaled = value * 100.0;
    let hundredths = (scaled + 0.5).floor();
    hundredths / 100.0
}

pub const ROUNDED_JS: &str = r#"
function hundredthsOf(value) {
  const hundredths = Math.round(value * 100);
  return hundredths / 100;
}
"#;
