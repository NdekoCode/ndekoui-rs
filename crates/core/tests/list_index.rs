//! Steps through a list with disabled items, as Base UI's list helpers take
//! them for composites, menus and selects.

use ndekoui_core::list_index::{first_enabled, is_outside, last_enabled, step_to_enabled};

const ALL_ENABLED: [bool; 4] = [false, false, false, false];
const ENDS_DISABLED: [bool; 5] = [true, false, false, false, true];
const ALL_DISABLED: [bool; 3] = [true, true, true];

#[test]
fn a_position_outside_the_list_names_no_item() {
    assert!(is_outside(3, -1));
    assert!(is_outside(3, 3));
    assert!(!is_outside(3, 0));
    assert!(!is_outside(3, 2));
    assert!(is_outside(0, 0));
}

#[test]
fn a_step_skips_disabled_items() {
    let flags = [false, true, true, false];
    assert_eq!(step_to_enabled(&flags, 0, false), 3);
    assert_eq!(step_to_enabled(&flags, 3, true), 0);
}

#[test]
fn a_step_with_no_enabled_item_ahead_leaves_the_list() {
    let flags = [false, true, true];
    assert_eq!(step_to_enabled(&flags, 0, false), 3);
    assert_eq!(step_to_enabled(&flags, 0, true), -1);
}

#[test]
fn the_first_and_last_enabled_items_skip_disabled_ends() {
    assert_eq!(first_enabled(&ENDS_DISABLED), 1);
    assert_eq!(last_enabled(&ENDS_DISABLED), 3);
    assert_eq!(first_enabled(&ALL_ENABLED), 0);
    assert_eq!(last_enabled(&ALL_ENABLED), 3);
}

#[test]
fn a_list_without_enabled_items_has_its_ends_outside() {
    assert_eq!(first_enabled(&ALL_DISABLED), 3);
    assert_eq!(last_enabled(&ALL_DISABLED), -1);
    assert_eq!(first_enabled(&[]), 0);
    assert_eq!(last_enabled(&[]), -1);
}
