pub fn is_pressed_in_group(values: &[String], value: &str) -> bool {
    values.iter().any(|held| held == value)
}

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

fn single_values(value: &str, pressed: bool) -> Vec<String> {
    if pressed {
        return vec![value.to_string()];
    }
    Vec::new()
}
