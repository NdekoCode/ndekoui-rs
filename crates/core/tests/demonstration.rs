//! The demonstration helpers against ndekoui's `demonstration` lib.

use ndekoui_core::demonstration::{
    PRESSED_QUIET, PRESSED_SOLID, hidden_if, key_delay_of, prefixes_of, pressed_quiet_of,
    pressed_solid_of, spoken_unless,
};

#[test]
fn a_pressed_control_takes_the_pressed_classes() {
    assert_eq!(pressed_solid_of(true), PRESSED_SOLID);
    assert_eq!(pressed_quiet_of(true), PRESSED_QUIET);
}

#[test]
fn a_control_at_rest_takes_no_class() {
    assert_eq!(pressed_solid_of(false), "");
    assert_eq!(pressed_quiet_of(false), "");
}

#[test]
fn prefixes_follow_each_key() {
    let prefixes = prefixes_of("hal");
    assert_eq!(prefixes, ["h", "ha", "hal"]);
}

#[test]
fn prefixes_keep_a_character_outside_the_basic_plane_whole() {
    let prefixes = prefixes_of("a😀b");
    assert_eq!(prefixes, ["a", "a😀", "a😀b"]);
}

#[test]
fn an_empty_text_has_no_prefix() {
    let prefixes = prefixes_of("");
    assert!(prefixes.is_empty());
}

#[test]
fn the_first_key_waits_longer() {
    assert_eq!(key_delay_of(0, 400, 42), 400);
    assert_eq!(key_delay_of(1, 400, 42), 42);
    assert_eq!(key_delay_of(7, 400, 42), 42);
}

#[test]
fn a_demonstration_hides_its_status() {
    assert_eq!(hidden_if(true), Some(true));
    assert_eq!(hidden_if(false), None);
}

#[test]
fn a_demonstration_is_not_read_aloud() {
    assert_eq!(spoken_unless(true, "Saved"), "");
    assert_eq!(spoken_unless(false, "Saved"), "Saved");
}
