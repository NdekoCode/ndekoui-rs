//! The radio group of Base UI 1.9.0: the keys of its composite, the picked
//! radio, and the pick on focus.

use ndekoui_core::composite::{CompositeItem, CompositeOrientation, Modifiers, composite_key_down};
use ndekoui_core::radio_group::{
    FocusReading, arrows_blocked_by, group_options, is_picked, marks_keyboard_move, picks_on_focus,
};

fn items(count: usize) -> Vec<CompositeItem> {
    let item = CompositeItem {
        disabled: false,
        active: false,
    };
    vec![item; count]
}

#[test]
fn options_take_both_arrows_with_the_loop_without_home_and_end() {
    let options = group_options(false);
    assert_eq!(options.orientation, CompositeOrientation::Both);
    assert!(options.loops);
    assert!(!options.home_and_end);
    assert!(!options.rtl);
    assert!(options.ignores_modifiers);
}

#[test]
fn options_keep_the_page_direction() {
    let options = group_options(true);
    assert!(options.rtl);
}

#[test]
fn down_and_right_move_forward() {
    let options = group_options(false);
    let plain = Modifiers::default();
    let three = items(3);
    let down = composite_key_down(options, "ArrowDown", plain, 0, &three);
    let right = composite_key_down(options, "ArrowRight", plain, 0, &three);
    assert_eq!(down, Some(1));
    assert_eq!(right, Some(1));
}

#[test]
fn up_from_the_first_loops_to_the_last() {
    let options = group_options(false);
    let plain = Modifiers::default();
    let three = items(3);
    let up = composite_key_down(options, "ArrowUp", plain, 0, &three);
    assert_eq!(up, Some(2));
}

#[test]
fn home_and_end_do_nothing() {
    let options = group_options(false);
    let plain = Modifiers::default();
    let three = items(3);
    let home = composite_key_down(options, "Home", plain, 1, &three);
    let end = composite_key_down(options, "End", plain, 1, &three);
    assert_eq!(home, None);
    assert_eq!(end, None);
}

#[test]
fn arrows_skip_a_disabled_radio() {
    let options = group_options(false);
    let plain = Modifiers::default();
    let mut three = items(3);
    three[1].disabled = true;
    let down = composite_key_down(options, "ArrowDown", plain, 0, &three);
    assert_eq!(down, Some(2));
}

#[test]
fn shift_lets_the_arrows_move() {
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    assert!(!arrows_blocked_by(shift));
    let options = group_options(false);
    let three = items(3);
    let down = composite_key_down(options, "ArrowDown", shift, 0, &three);
    assert_eq!(down, Some(1));
}

#[test]
fn control_alt_and_meta_block_the_arrows() {
    let control = Modifiers {
        control: true,
        ..Modifiers::default()
    };
    let alt = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    let meta = Modifiers {
        meta: true,
        ..Modifiers::default()
    };
    assert!(arrows_blocked_by(control));
    assert!(arrows_blocked_by(alt));
    assert!(arrows_blocked_by(meta));
    assert!(!arrows_blocked_by(Modifiers::default()));
}

#[test]
fn only_arrow_keys_mark_a_keyboard_move() {
    assert!(marks_keyboard_move("ArrowUp"));
    assert!(marks_keyboard_move("ArrowLeft"));
    assert!(!marks_keyboard_move("Tab"));
    assert!(!marks_keyboard_move(" "));
    assert!(!marks_keyboard_move("Home"));
}

#[test]
fn the_group_value_picks_its_radio() {
    assert!(is_picked(Some("weekly"), "weekly"));
    assert!(!is_picked(Some("weekly"), "daily"));
    assert!(!is_picked(None, "daily"));
}

#[test]
fn focus_picks_only_after_an_arrow_key() {
    let by_keyboard = FocusReading {
        moved_by_keyboard: true,
        ..FocusReading::default()
    };
    let by_tab = FocusReading::default();
    assert!(picks_on_focus(by_keyboard));
    assert!(!picks_on_focus(by_tab));
}

#[test]
fn focus_never_picks_a_locked_radio() {
    let disabled = FocusReading {
        moved_by_keyboard: true,
        disabled: true,
        read_only: false,
    };
    let read_only = FocusReading {
        moved_by_keyboard: true,
        disabled: false,
        read_only: true,
    };
    assert!(!picks_on_focus(disabled));
    assert!(!picks_on_focus(read_only));
}
