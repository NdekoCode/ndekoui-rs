//! Numbers as JavaScript rounds and prints them, so the styles and values
//! built here read as the ones ndekoui's React parts write.

/// `Math.round`: a half goes up, toward positive infinity.
pub(crate) fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    let fraction = value - floor;
    let goes_up = fraction >= 0.5;
    if goes_up {
        return floor + 1.0;
    }
    floor
}

/// Below this magnitude, and from the next one on, JavaScript prints a
/// number with an exponent.
const SMALLEST_PLAIN_NUMBER: f64 = 1e-6;
const LARGEST_PLAIN_NUMBER: f64 = 1e21;

/// A number as JavaScript prints it: the shortest form that reads back the
/// same, 0 for -0, and an exponent below a millionth and from 1e21 on.
pub(crate) fn js_number(value: f64) -> String {
    let is_zero = value == 0.0;
    if is_zero {
        return "0".to_string();
    }
    let is_infinite = value.is_infinite();
    if is_infinite {
        return infinity_of(value);
    }
    let magnitude = value.abs();
    let is_tiny = magnitude < SMALLEST_PLAIN_NUMBER;
    if is_tiny {
        return format!("{value:e}");
    }
    let is_huge = magnitude >= LARGEST_PLAIN_NUMBER;
    if is_huge {
        let written = format!("{value:e}");
        return written.replace('e', "e+");
    }
    format!("{value}")
}

fn infinity_of(value: f64) -> String {
    let is_negative = value < 0.0;
    if is_negative {
        return "-Infinity".to_string();
    }
    "Infinity".to_string()
}
