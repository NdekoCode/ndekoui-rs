//! The toggle and the toggle group of Base UI 1.9.0, without a DOM: whether
//! a toggle of a group is pressed, and the values the group holds once one
//! of its toggles is pressed or released.

/// Whether the toggle `value` is pressed in a group that holds `values`.
pub fn is_pressed_in_group(values: &[String], value: &str) -> bool {
    values.iter().any(|held| held == value)
}

/// The values a toggle group holds once its toggle `value` becomes
/// `pressed`, as Base UI's `ToggleGroup` sets them. A group that takes
/// several values adds the value to the end, or takes it out; any other
/// group holds that value alone, or nothing.
pub fn toggle_group_values(
    values: &[String],
    value: &str,
    pressed: bool,
    multiple: bool,
) -> Vec<String> {
    if !multiple {
        return single_values(value, pressed);
    }
    let mut next = values.to_vec();
    if pressed {
        next.push(value.to_string());
        return next;
    }
    let position = next.iter().position(|held| held == value);
    if let Some(index) = position {
        next.remove(index);
    }
    next
}

/// A group that takes one value holds the pressed toggle's value, or
/// nothing once it is released.
fn single_values(value: &str, pressed: bool) -> Vec<String> {
    if pressed {
        return vec![value.to_string()];
    }
    Vec::new()
}
