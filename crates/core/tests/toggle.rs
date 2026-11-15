//! The values of a toggle group as its toggles are pressed and released,
//! with one value at a time or several, as Base UI's `ToggleGroup` keeps
//! them.

use ndekoui_core::toggle::{is_pressed_in_group, toggle_group_values};

fn values(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn a_toggle_is_pressed_when_its_group_holds_its_value() {
    let held = values(&["list"]);
    assert!(is_pressed_in_group(&held, "list"));
    assert!(!is_pressed_in_group(&held, "board"));
    assert!(!is_pressed_in_group(&[], "list"));
}

#[test]
fn pressing_a_toggle_of_a_single_group_replaces_the_value() {
    let held = values(&["list"]);
    let next = toggle_group_values(&held, "board", true, false);
    assert_eq!(next, values(&["board"]));
}

#[test]
fn releasing_the_pressed_toggle_of_a_single_group_empties_it() {
    let held = values(&["list"]);
    let next = toggle_group_values(&held, "list", false, false);
    assert_eq!(next, values(&[]));
}

#[test]
fn pressing_a_toggle_of_a_multiple_group_adds_its_value_last() {
    let held = values(&["assigned"]);
    let next = toggle_group_values(&held, "due", true, true);
    assert_eq!(next, values(&["assigned", "due"]));
}

#[test]
fn releasing_a_toggle_of_a_multiple_group_takes_its_value_out() {
    let held = values(&["assigned", "due", "late"]);
    let next = toggle_group_values(&held, "due", false, true);
    assert_eq!(next, values(&["assigned", "late"]));
}

#[test]
fn releasing_a_value_the_group_does_not_hold_changes_nothing() {
    let held = values(&["assigned"]);
    let next = toggle_group_values(&held, "due", false, true);
    assert_eq!(next, values(&["assigned"]));
}
