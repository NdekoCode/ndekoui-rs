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

/// More fractional digits than the exact value of any `f64` has, so the
/// printed digits are exact.
const EXACT_DIGITS: usize = 1100;

/// `Number.prototype.toFixed`: `value` with `digits` decimals, rounded from
/// its exact binary value, a tie going up in magnitude. -0 prints as 0, a
/// magnitude from 1e21 on as JavaScript prints numbers.
#[allow(dead_code, reason = "the agent run item prints its durations with it")]
pub(crate) fn js_to_fixed(value: f64, digits: u8) -> String {
    let is_finite = value.is_finite();
    if !is_finite {
        return js_number(value);
    }
    let is_negative = value < 0.0;
    let sign = sign_of(is_negative);
    let magnitude = value.abs();
    let is_huge = magnitude >= LARGEST_PLAIN_NUMBER;
    if is_huge {
        let written = js_number(magnitude);
        return format!("{sign}{written}");
    }
    let fixed = fixed_magnitude(magnitude, usize::from(digits));
    format!("{sign}{fixed}")
}

fn sign_of(is_negative: bool) -> &'static str {
    if is_negative {
        return "-";
    }
    ""
}

/// The digits of a magnitude below 1e21 with `digits` decimals: its exact
/// digits cut after them, plus one when the next digit is 5 or more.
fn fixed_magnitude(magnitude: f64, digits: usize) -> String {
    let exact = format!("{magnitude:.EXACT_DIGITS$}");
    let (whole, fraction) = exact.split_once('.').unwrap_or((exact.as_str(), ""));
    let kept = &fraction[..digits];
    let next = fraction.as_bytes()[digits];
    let mut number: Vec<u8> = whole.bytes().chain(kept.bytes()).collect();
    let rounds_up = next >= b'5';
    if rounds_up {
        add_one(&mut number);
    }
    with_point(&number, digits)
}

/// Adds one to a number written in decimal digits.
fn add_one(number: &mut Vec<u8>) {
    for digit in number.iter_mut().rev() {
        let is_nine = *digit == b'9';
        if !is_nine {
            *digit += 1;
            return;
        }
        *digit = b'0';
    }
    number.insert(0, b'1');
}

/// The digits of `number` with a point before the last `digits`, without
/// leading zeros but one before the point.
fn with_point(number: &[u8], digits: usize) -> String {
    let first_digit = number.iter().position(|digit| *digit != b'0');
    let start = first_digit.unwrap_or(number.len());
    let significant = &number[start..];
    let shortest = digits + 1;
    let padding = shortest.saturating_sub(significant.len());
    let mut written = "0".repeat(padding);
    let digits_text = String::from_utf8_lossy(significant);
    written.push_str(&digits_text);
    if digits == 0 {
        return written;
    }
    let point = written.len() - digits;
    written.insert(point, '.');
    written
}

#[cfg(test)]
mod tests {
    use super::js_to_fixed;

    /// What `value.toFixed(digits)` gives in Node 24.
    const FIXED: [(f64, u8, &str); 31] = [
        (9.25, 1, "9.3"),
        (1.005, 2, "1.00"),
        (-0.0, 1, "0.0"),
        (2.5, 0, "3"),
        (0.5, 0, "1"),
        (1.5, 0, "2"),
        (-1.5, 0, "-2"),
        (1.45, 1, "1.4"),
        (99.99, 1, "100.0"),
        (123.456, 0, "123"),
        (0.000001, 7, "0.0000010"),
        (-0.0001, 2, "-0.00"),
        (f64::NAN, 2, "NaN"),
        (f64::INFINITY, 1, "Infinity"),
        (f64::NEG_INFINITY, 0, "-Infinity"),
        (1e21, 2, "1e+21"),
        (-1e21, 1, "-1e+21"),
        (1.23e-10, 2, "0.00"),
        (0.0, 3, "0.000"),
        (12.345, 2, "12.35"),
        (0.125, 2, "0.13"),
        (1234.5678, 1, "1234.6"),
        (999.95, 1, "1000.0"),
        (0.05, 1, "0.1"),
        (4.35, 1, "4.3"),
        (1e20, 2, "100000000000000000000.00"),
        (5e-324, 3, "0.000"),
        (0.1, 20, "0.10000000000000000555"),
        (3.0, 0, "3"),
        (65.4, 1, "65.4"),
        (1.0000000000000002, 15, "1.000000000000000"),
    ];

    #[test]
    fn prints_as_to_fixed_does() {
        for (value, digits, expected) in FIXED {
            let written = js_to_fixed(value, digits);
            assert_eq!(written, expected, "{value}.toFixed({digits})");
        }
    }
}
