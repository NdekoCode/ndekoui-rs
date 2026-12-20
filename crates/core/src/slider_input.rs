use crate::js::js_number;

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

pub fn typed_number(draft: &str) -> Option<f64> {
    let is_blank = draft.is_empty();
    let is_lone_minus = draft == "-";
    let is_empty = is_blank || is_lone_minus;
    if is_empty {
        return Some(0.0);
    }
    draft.parse().ok()
}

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

pub fn texts_of(values: &[f64]) -> Vec<String> {
    values.iter().map(|value| js_number(*value)).collect()
}

pub fn shows_reset(values: &[f64], default_values: &[f64]) -> bool {
    let has_same_length = values.len() == default_values.len();
    let is_at_default = values == default_values;
    has_same_length && !is_at_default
}
