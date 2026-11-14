//! The keyboard map and attributes of the headless button, as Base UI's
//! `Button` behaves for ndekoui: a `<button>`, a link, or another element
//! that the part activates, enabled, disabled, or disabled and focusable.

use ndekoui_core::button::{
    ButtonAttributes, ButtonElement, ButtonState, KeyEvent, KeyResponse, PressEvent, PressResponse,
    button_attributes, calls_key_handlers, key_down, key_up, press,
};

const ENABLED: ButtonState = ButtonState {
    disabled: false,
    focusable_when_disabled: false,
};

const DISABLED: ButtonState = ButtonState {
    disabled: true,
    focusable_when_disabled: false,
};

const FOCUSABLE_DISABLED: ButtonState = ButtonState {
    disabled: true,
    focusable_when_disabled: true,
};

const NOTHING: KeyResponse = KeyResponse {
    prevent_default: false,
    click: false,
};

fn own_key(key: &str) -> KeyEvent<'_> {
    KeyEvent {
        key,
        on_element: true,
        default_prevented: false,
    }
}

fn inner_key(key: &str) -> KeyEvent<'_> {
    KeyEvent {
        key,
        on_element: false,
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
fn a_native_button_is_typed_and_reachable() {
    let attributes = button_attributes(ButtonElement::Native, ENABLED);

    let expected = ButtonAttributes {
        button_type: Some("button"),
        role: None,
        tab_index: 0,
        disabled: false,
        aria_disabled: None,
        data_disabled: false,
    };
    assert_eq!(attributes, expected);
}

#[test]
fn a_disabled_native_button_uses_its_attribute() {
    let attributes = button_attributes(ButtonElement::Native, DISABLED);

    assert!(attributes.disabled);
    assert_eq!(attributes.aria_disabled, None);
    assert!(attributes.data_disabled);
    assert_eq!(attributes.tab_index, 0);
}

#[test]
fn a_focusable_disabled_native_button_is_announced_disabled() {
    let disabled = button_attributes(ButtonElement::Native, FOCUSABLE_DISABLED);
    let enabled_state = ButtonState {
        disabled: false,
        focusable_when_disabled: true,
    };
    let enabled = button_attributes(ButtonElement::Native, enabled_state);

    assert!(!disabled.disabled);
    assert_eq!(disabled.aria_disabled, Some(true));
    assert_eq!(enabled.aria_disabled, Some(false));
}

#[test]
fn another_element_takes_the_button_role() {
    let attributes = button_attributes(ButtonElement::Other, ENABLED);

    assert_eq!(attributes.button_type, None);
    assert_eq!(attributes.role, Some("button"));
    assert_eq!(attributes.tab_index, 0);
    assert_eq!(attributes.aria_disabled, None);
}

#[test]
fn a_disabled_element_leaves_the_tab_order_unless_it_stays_focusable() {
    let unreachable = button_attributes(ButtonElement::Other, DISABLED);
    let reachable = button_attributes(ButtonElement::Other, FOCUSABLE_DISABLED);

    assert_eq!(unreachable.tab_index, -1);
    assert_eq!(unreachable.aria_disabled, Some(true));
    assert!(!unreachable.disabled);
    assert_eq!(reachable.tab_index, 0);
    assert_eq!(reachable.aria_disabled, Some(true));
}

#[test]
fn a_native_button_leaves_its_keys_to_the_browser() {
    let enter = key_down(ButtonElement::Native, ENABLED, own_key("Enter"));
    let space_down = key_down(ButtonElement::Native, ENABLED, own_key(" "));
    let space_up = key_up(ButtonElement::Native, ENABLED, own_key(" "));

    assert_eq!(enter, NOTHING);
    assert_eq!(space_down, NOTHING);
    assert_eq!(space_up, NOTHING);
}

#[test]
fn another_element_clicks_on_enter_at_once() {
    let response = key_down(ButtonElement::Other, ENABLED, own_key("Enter"));

    let expected = KeyResponse {
        prevent_default: true,
        click: true,
    };
    assert_eq!(response, expected);
}

#[test]
fn another_element_clicks_when_space_is_released() {
    let down = key_down(ButtonElement::Other, ENABLED, own_key(" "));
    let up = key_up(ButtonElement::Other, ENABLED, own_key(" "));

    let pressed = KeyResponse {
        prevent_default: true,
        click: false,
    };
    let released = KeyResponse {
        prevent_default: false,
        click: true,
    };
    assert_eq!(down, pressed);
    assert_eq!(up, released);
}

#[test]
fn a_key_from_inside_the_element_does_not_activate_it() {
    let enter = key_down(ButtonElement::Other, ENABLED, inner_key("Enter"));
    let space = key_up(ButtonElement::Other, ENABLED, inner_key(" "));

    assert_eq!(enter, NOTHING);
    assert_eq!(space, NOTHING);
}

#[test]
fn a_prevented_key_does_not_activate_the_element() {
    let enter = key_down(ButtonElement::Other, ENABLED, prevented_key("Enter"));
    let space = key_up(ButtonElement::Other, ENABLED, prevented_key(" "));

    assert_eq!(enter, NOTHING);
    assert_eq!(space, NOTHING);
}

#[test]
fn another_key_does_nothing() {
    let response = key_down(ButtonElement::Other, ENABLED, own_key("a"));

    assert_eq!(response, NOTHING);
}

#[test]
fn a_link_follows_enter_and_clicks_when_space_is_released() {
    let enter = key_down(ButtonElement::Link, ENABLED, own_key("Enter"));
    let space_down = key_down(ButtonElement::Link, ENABLED, own_key(" "));
    let space_up = key_up(ButtonElement::Link, ENABLED, own_key(" "));

    let stops_scroll = KeyResponse {
        prevent_default: true,
        click: false,
    };
    let released = KeyResponse {
        prevent_default: false,
        click: true,
    };
    assert_eq!(enter, NOTHING);
    assert_eq!(space_down, stops_scroll);
    assert_eq!(space_up, released);
}

#[test]
fn a_focusable_disabled_button_lets_only_tab_through() {
    let tab = key_down(ButtonElement::Native, FOCUSABLE_DISABLED, own_key("Tab"));
    let enter = key_down(ButtonElement::Native, FOCUSABLE_DISABLED, own_key("Enter"));
    let space = key_down(ButtonElement::Other, FOCUSABLE_DISABLED, own_key(" "));

    let stopped = KeyResponse {
        prevent_default: true,
        click: false,
    };
    assert_eq!(tab, NOTHING);
    assert_eq!(enter, stopped);
    assert_eq!(space, stopped);
}

#[test]
fn a_disabled_button_never_clicks() {
    let down = key_down(ButtonElement::Other, DISABLED, own_key("Enter"));
    let up = key_up(ButtonElement::Other, DISABLED, own_key(" "));
    let focusable_up = key_up(ButtonElement::Other, FOCUSABLE_DISABLED, own_key(" "));

    assert_eq!(down, NOTHING);
    assert_eq!(up, NOTHING);
    assert_eq!(focusable_up, NOTHING);
}

#[test]
fn a_disabled_button_skips_the_callers_key_handlers() {
    assert!(calls_key_handlers(ENABLED));
    assert!(!calls_key_handlers(DISABLED));
    assert!(!calls_key_handlers(FOCUSABLE_DISABLED));
}

#[test]
fn an_enabled_button_passes_its_presses_on() {
    let response = press(ENABLED, PressEvent::Click);

    let expected = PressResponse {
        prevent_default: false,
        calls_handler: true,
    };
    assert_eq!(response, expected);
}

#[test]
fn a_disabled_button_swallows_its_presses() {
    let click = press(DISABLED, PressEvent::Click);
    let pointer_down = press(DISABLED, PressEvent::PointerDown);
    let mouse_down = press(DISABLED, PressEvent::MouseDown);

    let swallowed = PressResponse {
        prevent_default: true,
        calls_handler: false,
    };
    let skipped = PressResponse {
        prevent_default: false,
        calls_handler: false,
    };
    assert_eq!(click, swallowed);
    assert_eq!(pointer_down, swallowed);
    assert_eq!(mouse_down, skipped);
}
