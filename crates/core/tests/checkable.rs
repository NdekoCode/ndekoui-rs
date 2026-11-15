//! The attributes and keys of the checkbox, the switch and the radio, as
//! Base UI 1.9.0 gives them to the `<span>` each draws.

use ndekoui_core::button::{KeyEvent, KeyResponse};
use ndekoui_core::checkable::{
    CheckableControl, CheckableKeyResponse, CheckableState, checkable_key_down, checkable_key_up,
};

const NOTHING: CheckableKeyResponse = CheckableKeyResponse {
    prevent_default: false,
    click: false,
    submits_form: false,
};

const ENTER: &str = "Enter";
const SPACE: &str = " ";

fn own_key(key: &str) -> KeyEvent<'_> {
    KeyEvent {
        key,
        on_element: true,
        default_prevented: false,
    }
}

fn prevented_key(key: &str) -> KeyEvent<'_> {
    KeyEvent {
        key,
        on_element: true,
        default_prevented: true,
    }
}

#[test]
fn each_control_has_its_role() {
    assert_eq!(CheckableControl::Checkbox.role(), "checkbox");
    assert_eq!(CheckableControl::Switch.role(), "switch");
    assert_eq!(CheckableControl::Radio.role(), "radio");
}

fn state(checked: bool, indeterminate: bool) -> CheckableState {
    CheckableState {
        checked,
        indeterminate,
        ..CheckableState::default()
    }
}

#[test]
fn an_enabled_control_is_in_the_tab_order() {
    let enabled = CheckableState::default();

    assert_eq!(enabled.tab_index(), 0);
    assert_eq!(enabled.aria_disabled(), None);
    assert_eq!(enabled.data_disabled(), None);
}

#[test]
fn a_disabled_control_leaves_the_tab_order_and_says_so() {
    let disabled = CheckableState {
        disabled: true,
        ..CheckableState::default()
    };

    assert_eq!(disabled.tab_index(), -1);
    assert_eq!(disabled.aria_disabled(), Some("true"));
    assert_eq!(disabled.data_disabled(), Some(""));
    assert!(disabled.ignores_clicks());
}

#[test]
fn aria_checked_follows_the_state() {
    assert_eq!(state(true, false).aria_checked(), "true");
    assert_eq!(state(false, false).aria_checked(), "false");
    assert_eq!(state(true, true).aria_checked(), "mixed");
    assert_eq!(state(false, true).aria_checked(), "mixed");
}

#[test]
fn the_checked_marks_leave_an_indeterminate_checkbox() {
    assert_eq!(state(true, false).data_checked(), Some(""));
    assert_eq!(state(true, false).data_unchecked(), None);
    assert_eq!(state(false, false).data_checked(), None);
    assert_eq!(state(false, false).data_unchecked(), Some(""));
    assert_eq!(state(true, true).data_checked(), None);
    assert_eq!(state(false, true).data_unchecked(), None);
    assert_eq!(state(false, true).data_indeterminate(), Some(""));
}

#[test]
fn the_indicator_shows_while_ticked_or_mixed() {
    assert!(state(true, false).shows_indicator());
    assert!(state(false, true).shows_indicator());
    assert!(!state(false, false).shows_indicator());
}

#[test]
fn a_read_only_required_control_says_so() {
    let read_only = CheckableState {
        read_only: true,
        required: true,
        ..CheckableState::default()
    };

    assert_eq!(read_only.aria_readonly(), Some("true"));
    assert_eq!(read_only.aria_required(), Some("true"));
    assert_eq!(read_only.data_readonly(), Some(""));
    assert_eq!(read_only.data_required(), Some(""));
    assert!(read_only.ignores_clicks());
}

#[test]
fn a_plain_control_has_no_read_only_or_required_marks() {
    let plain = CheckableState::default();

    assert_eq!(plain.aria_readonly(), None);
    assert_eq!(plain.aria_required(), None);
    assert_eq!(plain.data_readonly(), None);
    assert_eq!(plain.data_required(), None);
    assert!(!plain.ignores_clicks());
}

#[test]
fn space_stops_the_scroll_and_waits_for_its_release() {
    let expected = CheckableKeyResponse {
        prevent_default: true,
        click: false,
        submits_form: false,
    };
    for control in [
        CheckableControl::Checkbox,
        CheckableControl::Switch,
        CheckableControl::Radio,
    ] {
        let response = checkable_key_down(control, false, own_key(SPACE));
        assert_eq!(response, expected, "{control:?}");
    }
}

#[test]
fn releasing_space_clicks() {
    let response = checkable_key_up(false, own_key(SPACE));

    let expected = KeyResponse {
        prevent_default: false,
        click: true,
    };
    assert_eq!(response, expected);
}

#[test]
fn releasing_a_prevented_space_does_not_click() {
    let response = checkable_key_up(false, prevented_key(SPACE));

    assert!(!response.click);
}

#[test]
fn enter_sends_a_checkbox_form_without_ticking_it() {
    let response = checkable_key_down(CheckableControl::Checkbox, false, own_key(ENTER));

    let expected = CheckableKeyResponse {
        prevent_default: true,
        click: false,
        submits_form: true,
    };
    assert_eq!(response, expected);
}

#[test]
fn a_prevented_enter_sends_no_form() {
    let response = checkable_key_down(CheckableControl::Checkbox, false, prevented_key(ENTER));

    assert!(!response.submits_form);
    assert!(!response.click);
}

#[test]
fn enter_turns_a_switch() {
    let response = checkable_key_down(CheckableControl::Switch, false, own_key(ENTER));

    let expected = CheckableKeyResponse {
        prevent_default: true,
        click: true,
        submits_form: false,
    };
    assert_eq!(response, expected);
}

#[test]
fn enter_does_nothing_to_a_radio() {
    let response = checkable_key_down(CheckableControl::Radio, false, own_key(ENTER));

    assert!(response.prevent_default);
    assert!(!response.click);
    assert!(!response.submits_form);
}

#[test]
fn a_disabled_control_ignores_keys() {
    for control in [
        CheckableControl::Checkbox,
        CheckableControl::Switch,
        CheckableControl::Radio,
    ] {
        let down_enter = checkable_key_down(control, true, own_key(ENTER));
        let down_space = checkable_key_down(control, true, own_key(SPACE));
        assert_eq!(down_enter, NOTHING, "{control:?}");
        assert_eq!(down_space, NOTHING, "{control:?}");
    }
    let up_space = checkable_key_up(true, own_key(SPACE));
    assert!(!up_space.click);
}

#[test]
fn other_keys_pass_through() {
    for control in [
        CheckableControl::Checkbox,
        CheckableControl::Switch,
        CheckableControl::Radio,
    ] {
        let response = checkable_key_down(control, false, own_key("a"));
        assert_eq!(response, NOTHING, "{control:?}");
    }
}
