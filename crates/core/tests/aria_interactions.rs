//! Expected callbacks follow `react-aria` 3.53.1's `usePress`, `useHover`
//! and `useFocusVisible`.

use ndekoui_core::aria_interactions::{
    ActiveElement, ClickShape, HoverTracker, Modality, ModalityKey, ModalityTracker, PointerShape,
    PressCallback, PressPointer, PressTracker, is_press_key, is_text_input_type, is_virtual_click,
    is_virtual_pointer, key_reaches_rings, prevents_key_default,
};

fn key(key: &str) -> ModalityKey<'_> {
    ModalityKey {
        key,
        meta: false,
        alt: false,
        ctrl: false,
        is_mac: true,
    }
}

#[test]
fn shows_focus_rings_unless_a_pointer_was_used_last() {
    let mut modality = ModalityTracker::default();
    assert!(modality.is_focus_visible());
    assert_eq!(modality.pointer(true), Some(Modality::Pointer));
    assert!(!modality.is_focus_visible());
    assert_eq!(modality.key(key("Tab")), Some(Modality::Keyboard));
    assert!(modality.is_focus_visible());
    modality.pointer(false);
    assert!(!modality.is_focus_visible());
    let shortcut = ModalityKey {
        ctrl: true,
        ..key("c")
    };
    assert_eq!(modality.key(shortcut), None);
    assert_eq!(modality.key(key("Shift")), None);
    assert!(!modality.is_focus_visible());
}

#[test]
fn keeps_rings_asleep_for_keys_typed_into_text() {
    let segment = ActiveElement {
        input_type: None,
        edits_text: true,
    };
    let text_input = ActiveElement {
        input_type: Some("text"),
        edits_text: false,
    };
    let checkbox = ActiveElement {
        input_type: Some("checkbox"),
        edits_text: false,
    };
    let button = ActiveElement {
        input_type: None,
        edits_text: false,
    };
    assert!(!key_reaches_rings("2", segment));
    assert!(!key_reaches_rings("ArrowRight", segment));
    assert!(!key_reaches_rings("a", text_input));
    assert!(key_reaches_rings("Tab", segment));
    assert!(key_reaches_rings("Escape", text_input));
    assert!(key_reaches_rings("a", checkbox));
    assert!(key_reaches_rings("ArrowDown", button));
}

#[test]
fn reads_which_inputs_take_text() {
    assert!(is_text_input_type("text"));
    assert!(is_text_input_type("search"));
    assert!(is_text_input_type("number"));
    assert!(!is_text_input_type("radio"));
    assert!(!is_text_input_type("submit"));
}

#[test]
fn counts_an_unannounced_focus_as_virtual() {
    let mut modality = ModalityTracker::default();
    modality.pointer(true);
    assert_eq!(modality.element_focus(), None);
    assert_eq!(modality.element_focus(), Some(Modality::Virtual));
    assert!(modality.is_focus_visible());
    modality.pointer(true);
    modality.element_focus();
    modality.focus_call();
    assert_eq!(modality.element_focus(), None);
    assert!(!modality.is_focus_visible());
    modality.window_blur();
    assert_eq!(modality.element_focus(), None);
}

#[test]
fn presses_with_a_mouse_until_the_click() {
    let mut press = PressTracker::default();
    let down = press.pointer_down(0, 1, "mouse", false, false);
    assert_eq!(down.callbacks, [PressCallback::Start(PressPointer::Mouse)]);
    assert!(down.stops);
    assert!(down.listens_for_release);
    assert!(press.shows_pressed());
    let up = press.page_pointer_up(1, 0, true, false);
    assert!(up.callbacks.is_empty());
    let click = press.click(0, false, false);
    assert_eq!(
        click.callbacks,
        [
            PressCallback::Up(PressPointer::Mouse),
            PressCallback::End(PressPointer::Mouse),
            PressCallback::Press(PressPointer::Mouse),
        ]
    );
    assert!(click.stops_listening);
    assert!(!press.shows_pressed());
    assert!(!press.is_pressed());
}

#[test]
fn stops_showing_pressed_while_the_pointer_is_away() {
    let mut press = PressTracker::default();
    press.pointer_down(0, 7, "mouse", false, false);
    let left = press.pointer_leave(7, false, false);
    assert_eq!(left.callbacks, [PressCallback::End(PressPointer::Mouse)]);
    assert!(!press.shows_pressed());
    let back = press.pointer_enter(7, false);
    assert_eq!(back.callbacks, [PressCallback::Start(PressPointer::Mouse)]);
    let released_away = press.page_pointer_up(7, 0, false, false);
    assert_eq!(
        released_away.callbacks,
        [PressCallback::End(PressPointer::Mouse)]
    );
    assert!(!press.is_pressed());
    assert!(press.click(0, false, false).callbacks.is_empty());
}

#[test]
fn cancels_on_exit_when_asked() {
    let mut press = PressTracker::default();
    press.pointer_down(0, 2, "touch", false, false);
    let left = press.pointer_leave(2, true, false);
    assert_eq!(left.callbacks, [PressCallback::End(PressPointer::Touch)]);
    assert!(left.stops_listening);
    assert!(!press.is_pressed());
    assert!(press.pointer_enter(2, false).callbacks.is_empty());
}

#[test]
fn ends_a_press_that_began_elsewhere() {
    let mut press = PressTracker::default();
    let up = press.pointer_up_here(0, "mouse", false);
    assert_eq!(up.callbacks, [PressCallback::Up(PressPointer::Mouse)]);
    let mut pressing = PressTracker::default();
    pressing.pointer_down(0, 1, "mouse", false, false);
    assert!(
        pressing
            .pointer_up_here(0, "mouse", false)
            .callbacks
            .is_empty()
    );
}

#[test]
fn presses_with_enter_or_space() {
    assert!(is_press_key("Enter", "Enter"));
    assert!(is_press_key(" ", "Space"));
    assert!(!is_press_key("a", "KeyA"));
    let mut press = PressTracker::default();
    let down = press.key_down(false, false);
    assert_eq!(
        down.callbacks,
        [PressCallback::Start(PressPointer::Keyboard)]
    );
    assert!(down.stops);
    assert!(down.prevents_default);
    let repeat = press.key_down(true, false);
    assert!(repeat.callbacks.is_empty());
    assert!(press.click(0, false, false).callbacks.is_empty());
    let up = press.page_key_up(false, true, false);
    assert_eq!(
        up.callbacks,
        [
            PressCallback::Up(PressPointer::Keyboard),
            PressCallback::End(PressPointer::Keyboard),
            PressCallback::Press(PressPointer::Keyboard),
        ]
    );
    assert!(up.stops_listening);
    assert!(!press.is_pressed());
}

#[test]
fn lets_keys_through_a_disabled_part() {
    let mut press = PressTracker::default();
    let down = press.key_down(false, true);
    assert!(down.callbacks.is_empty());
    assert!(!down.stops);
    let up = press.page_key_up(false, true, true);
    assert!(up.callbacks.is_empty());
}

#[test]
fn presses_at_once_on_a_virtual_click() {
    let mut press = PressTracker::default();
    let click = press.click(0, true, false);
    assert_eq!(
        click.callbacks,
        [
            PressCallback::Start(PressPointer::Virtual),
            PressCallback::Up(PressPointer::Virtual),
            PressCallback::End(PressPointer::Virtual),
            PressCallback::Press(PressPointer::Virtual),
        ]
    );
    let mut disabled = PressTracker::default();
    let refused = disabled.click(0, true, true);
    assert!(refused.callbacks.is_empty());
    assert!(refused.prevents_default);
}

#[test]
fn hovers_with_a_mouse_never_a_finger() {
    let mut hover = HoverTracker::default();
    assert!(!hover.pointer_enter("touch", false, false));
    assert!(!hover.pointer_enter("mouse", true, false));
    assert!(hover.pointer_enter("mouse", false, false));
    assert!(hover.is_hovered);
    assert!(!hover.pointer_enter("mouse", false, false));
    assert!(!hover.pointer_leave("mouse", true));
    assert!(hover.pointer_leave("mouse", false));
    assert!(!hover.is_hovered);
    hover.pointer_enter("pen", false, false);
    assert!(hover.disable("pen"));
    assert!(!hover.pointer_enter("mouse", false, true));
}

#[test]
fn waits_for_the_click_after_a_release_over_the_part() {
    let mut press = PressTracker::default();
    press.pointer_down(0, 3, "pen", false, false);
    let released = press.page_pointer_up(3, 0, true, false);
    assert!(released.awaits_click);
    assert!(released.callbacks.is_empty());
    let elsewhere = press.page_pointer_up(4, 0, true, false);
    assert!(!elsewhere.awaits_click);
}

#[test]
fn tells_screen_readers_from_pointers() {
    let reader = PointerShape {
        width: 0.0,
        height: 0.0,
        pressure: 0.0,
        detail: 0,
        pointer_type: "mouse",
    };
    assert!(is_virtual_pointer(reader, false));
    assert!(!is_virtual_pointer(reader, true));
    let talkback = PointerShape {
        width: 1.0,
        height: 1.0,
        ..reader
    };
    assert!(is_virtual_pointer(talkback, true));
    let mouse = PointerShape {
        pressure: 0.5,
        detail: 1,
        ..talkback
    };
    assert!(!is_virtual_pointer(mouse, false));
    let script_click = ClickShape {
        detail: 0,
        pointer_type: "",
        buttons: 0,
        moz_input_source: None,
        is_trusted: false,
    };
    assert!(is_virtual_click(script_click, false));
    let mouse_click = ClickShape {
        detail: 1,
        pointer_type: "mouse",
        ..script_click
    };
    assert!(!is_virtual_click(mouse_click, false));
    let firefox_reader = ClickShape {
        moz_input_source: Some(0.0),
        is_trusted: true,
        ..mouse_click
    };
    assert!(is_virtual_click(firefox_reader, false));
    assert!(prevents_key_default(" ", true));
    assert!(prevents_key_default("Enter", false));
    assert!(!prevents_key_default("Enter", true));
}
