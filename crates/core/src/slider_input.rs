//! The rules of ndekoui's `useSliderWithInput`, without a DOM: which drafts
//! a number field beside a slider accepts, the value a typed number gives a
//! thumb, and when the slider has left its default values.

use crate::js::js_number;

/// Whether `draft` reads as a decimal number being typed: an optional minus,
/// digits, at most one point, as ndekoui's `DECIMAL_DRAFT` matches it. An
/// empty draft and a lone minus count.
pub fn is_decimal_draft(draft: &str) -> bool {
    let unsigned = draft.strip_prefix('-').unwrap_or(draft);
    let mut has_point = false;
    for character in unsigned.chars() {
        let is_point = character == '.';
        if is_point {
            if has_point {
                return false;
            }
            has_point = true;
            continue;
        }
        let is_digit = character.is_ascii_digit();
        if !is_digit {
            return false;
        }
    }
    true
}

/// The number a field holds: 0 for an empty draft or a lone minus, `None`
/// when JavaScript's `parseFloat` reads no number (a lone point, say).
pub fn typed_number(draft: &str) -> Option<f64> {
    let is_blank = draft.is_empty();
    let is_lone_minus = draft == "-";
    let is_empty = is_blank || is_lone_minus;
    if is_empty {
        return Some(0.0);
    }
    draft.parse().ok()
}

/// The value a typed number gives the thumb at `index`: held between `min`
/// and `max`, then between the thumb's neighbours.
pub fn allowed_value(typed: f64, index: usize, values: &[f64], min: f64, max: f64) -> f64 {
    let at_least_min = typed.max(min);
    let in_range = at_least_min.min(max);
    let mut allowed = in_range;
    let lower = index.checked_sub(1).and_then(|before| values.get(before));
    if let Some(lower) = lower {
        allowed = allowed.max(*lower);
    }
    let upper = values.get(index + 1);
    if let Some(upper) = upper {
        allowed = allowed.min(*upper);
    }
    allowed
}

/// The text of each value, as JavaScript's `String` writes a number.
pub fn texts_of(values: &[f64]) -> Vec<String> {
    values.iter().map(|value| js_number(*value)).collect()
}

/// Whether the slider shows a reset: it has as many values as its default
/// and at least one differs.
pub fn shows_reset(values: &[f64], default_values: &[f64]) -> bool {
    let has_same_length = values.len() == default_values.len();
    let is_at_default = values == default_values;
    has_same_length && !is_at_default
}
