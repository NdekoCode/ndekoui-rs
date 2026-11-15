//! The attributes and keyboard map of a button inside a composite, as Base
//! UI's `useButton` gives them to a toggle in a toggle group or a tab in a
//! tab list: enabled, disabled, and disabled while staying focusable.

use ndekoui_core::button::{
    ButtonElement, CompositeButtonAttributes, CompositeButtonState, KeyEvent, KeyResponse,
    composite_button_attributes, composite_key_down, composite_key_up,
};

/// A toggle in a toggle group leaves `focusableWhenDisabled` out.
const TOGGLE: CompositeButtonState = CompositeButtonState {
    disabled: false,
    focusable_when_disabled: None,
};

const DISABLED_TOGGLE: CompositeButtonState = CompositeButtonState {
    disabled: true,
    focusable_when_disabled: None,
};

/// A tab stays focusable when disabled.
const DISABLED_TAB: CompositeButtonState = CompositeButtonState {
    disabled: true,
    focusable_when_disabled: Some(true),
};

const DISABLED_UNFOCUSABLE: CompositeButtonState = CompositeButtonState {
    disabled: true,
    focusable_when_disabled: Some(false),
};

const NOTHING: KeyResponse = KeyResponse {
    prevent_default: false,
    click: false,
};

const CLICK: KeyResponse = KeyResponse {
    prevent_default: true,
    click: true,
};

const STOP: KeyResponse = KeyResponse {
    prevent_default: true,
    click: false,
};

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

fn inner_key(key: &str) -> KeyEvent<'_> {
    KeyEvent {
        key,
        on_element: false,
        default_prevented: false,
    }
}

#[test]
fn an_enabled_toggle_is_announced_as_enabled() {
    let attributes = composite_button_attributes(ButtonElement::Native, TOGGLE);
    let expected = CompositeButtonAttributes {
        button_type: Some("button"),
        role: None,
        disabled: false,
        aria_disabled: Some(false),
        data_disabled: false,
    };
    assert_eq!(attributes, expected);
}

#[test]
fn a_disabled_toggle_is_disabled_and_announced() {
    let attributes = composite_button_attributes(ButtonElement::Native, DISABLED_TOGGLE);
    let expected = CompositeButtonAttributes {
        button_type: Some("button"),
        role: None,
        disabled: true,
        aria_disabled: Some(true),
        data_disabled: true,
    };
    assert_eq!(attributes, expected);
}

#[test]
fn a_disabled_tab_stays_focusable() {
    let attributes = composite_button_attributes(ButtonElement::Native, DISABLED_TAB);
    assert!(!attributes.disabled);
    assert_eq!(attributes.aria_disabled, Some(true));
    assert!(attributes.data_disabled);
}

#[test]
fn an_unfocusable_disabled_item_is_only_disabled() {
    let attributes = composite_button_attributes(ButtonElement::Native, DISABLED_UNFOCUSABLE);
    assert!(attributes.disabled);
    assert_eq!(attributes.aria_disabled, None);
}

#[test]
fn another_element_takes_the_button_role() {
    let enabled = composite_button_attributes(ButtonElement::Other, TOGGLE);
    let disabled = composite_button_attributes(ButtonElement::Other, DISABLED_TOGGLE);
    assert_eq!(enabled.button_type, None);
    assert_eq!(enabled.role, Some("button"));
    assert_eq!(enabled.aria_disabled, None);
    assert!(!enabled.disabled);
    assert_eq!(disabled.aria_disabled, Some(true));
    assert!(!disabled.disabled);
}

#[test]
fn space_clicks_a_composite_button_as_it_is_pressed() {
    let down = composite_key_down(ButtonElement::Native, TOGGLE, own_key(" "), false);
    let up = composite_key_up(ButtonElement::Native, TOGGLE, own_key(" "));
    assert_eq!(down, CLICK);
    assert_eq!(up, STOP);
}

#[test]
fn enter_is_left_to_the_browser_on_a_composite_button() {
    let down = composite_key_down(ButtonElement::Native, TOGGLE, own_key("Enter"), false);
    let up = composite_key_up(ButtonElement::Native, TOGGLE, own_key("Enter"));
    assert_eq!(down, NOTHING);
    assert_eq!(up, NOTHING);
}

#[test]
fn enter_clicks_another_composite_element() {
    let down = composite_key_down(ButtonElement::Other, TOGGLE, own_key("Enter"), false);
    let prevented = composite_key_down(ButtonElement::Other, TOGGLE, prevented_key("Enter"), false);
    assert_eq!(down, CLICK);
    assert_eq!(prevented, NOTHING);
}

#[test]
fn space_clicks_a_composite_link_as_it_is_pressed() {
    let down = composite_key_down(ButtonElement::Link, TOGGLE, own_key(" "), false);
    let enter = composite_key_down(ButtonElement::Link, TOGGLE, own_key("Enter"), false);
    assert_eq!(down, CLICK);
    assert_eq!(enter, NOTHING);
}

#[test]
fn a_key_from_inside_the_item_is_left_alone() {
    let down = composite_key_down(ButtonElement::Native, TOGGLE, inner_key(" "), false);
    let up = composite_key_up(ButtonElement::Native, TOGGLE, inner_key(" "));
    assert_eq!(down, NOTHING);
    assert_eq!(up, NOTHING);
}

#[test]
fn typeahead_keeps_space_on_a_menu_item() {
    let typed = composite_key_down(ButtonElement::Other, TOGGLE, prevented_key(" "), true);
    let toggle = composite_key_down(ButtonElement::Native, TOGGLE, prevented_key(" "), false);
    assert_eq!(typed, NOTHING);
    assert_eq!(toggle, CLICK);
}

#[test]
fn a_disabled_composite_button_ignores_keys() {
    let down = composite_key_down(ButtonElement::Native, DISABLED_TOGGLE, own_key(" "), false);
    let up = composite_key_up(ButtonElement::Native, DISABLED_TOGGLE, own_key(" "));
    assert_eq!(down, NOTHING);
    assert_eq!(up, NOTHING);
}

#[test]
fn a_focusable_disabled_tab_stops_every_key_but_tab() {
    let space = composite_key_down(ButtonElement::Native, DISABLED_TAB, own_key(" "), false);
    let tab = composite_key_down(ButtonElement::Native, DISABLED_TAB, own_key("Tab"), false);
    assert_eq!(space, STOP);
    assert_eq!(tab, NOTHING);
}

#[test]
fn presses_read_only_whether_the_button_is_disabled() {
    let enabled = TOGGLE.button_state();
    let disabled = DISABLED_TAB.button_state();
    assert!(!enabled.disabled);
    assert!(disabled.disabled);
    assert!(disabled.focusable_when_disabled);
}
