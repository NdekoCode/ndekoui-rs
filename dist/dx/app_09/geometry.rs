const POINTS: u32 = 40;

const WIDTH: f64 = 100.0;

const HEIGHT: f64 = 40.0;

const ROOM: f64 = 3.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    pub line: String,
    pub area: String,
}

fn scrambled(seed: u32) -> u32 {
    let mut value = seed.wrapping_mul(2_654_435_761);
    value ^= value >> 15;
    value = value.wrapping_mul(3_266_489_917);
    value ^ (value >> 13)
}

fn swing_of(seed: u32) -> f64 {
    let share = f64::from(scrambled(seed) % 1_000) / 1_000.0;
    share * 2.0 - 1.0
}

pub fn values_of(days: u32, end: f64) -> Vec<f64> {
    let reach = 0.004 * f64::from(days).sqrt();
    let mut backwards = vec![end];
    let mut value = end;
    for place in 1..POINTS {
        let swing = swing_of(days * 1_000 + place);
        value *= 1.0 - swing * reach - reach * 0.12;
        backwards.push(value);
    }
    backwards.reverse();
    backwards
}

pub fn curve_of(values: &[f64]) -> Curve {
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (high - low).max(0.01);
    let last = values.len().saturating_sub(1).max(1) as f64;
    let mut line = String::new();
    for (index, value) in values.iter().enumerate() {
        let x = index as f64 / last * WIDTH;
        let share = (high - value) / span;
        let y = ROOM + share * (HEIGHT - ROOM * 2.0);
        let command = command_of(index);
        line.push_str(&format!("{command}{x:.2} {y:.2} "));
    }
    let area = format!("{line}L{WIDTH} {HEIGHT} L0 {HEIGHT} Z");
    Curve { line, area }
}

fn command_of(index: usize) -> &'static str {
    if index == 0 {
        return "M";
    }
    "L"
}
