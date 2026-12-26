pub fn hundredths_of(value: f64) -> f64 {
    let scaled = value * 100.0;
    let hundredths = (scaled + 0.5).floor();
    hundredths / 100.0
}
