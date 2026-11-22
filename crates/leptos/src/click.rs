//! The click a part makes for the user, as Base UI's
//! `dispatchClickWithModifiers` makes it: a `PointerEvent` that bubbles,
//! with no pointer type, a `detail` of 0, and the modifier keys of the event
//! that caused it, which `HTMLElement.click()` would drop. A click that
//! stands for a mouse gesture carries a `detail` of 1 and the `mouse` pointer
//! type instead, so listeners do not take it for a keyboard activation.

use web_sys::{EventTarget, KeyboardEvent, MouseEvent, PointerEvent, PointerEventInit};

const CLICK: &str = "click";
const NO_POINTER: &str = "";
const MOUSE_POINTER: &str = "mouse";
const KEYBOARD_DETAIL: i32 = 0;
const MOUSE_DETAIL: i32 = 1;

/// The modifier keys held during the event that causes a click.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Modifiers {
    shift: bool,
    ctrl: bool,
    alt: bool,
    meta: bool,
}

impl Modifiers {
    /// The modifier keys of a key event.
    pub(crate) fn of_key(event: &KeyboardEvent) -> Self {
        Self {
            shift: event.shift_key(),
            ctrl: event.ctrl_key(),
            alt: event.alt_key(),
            meta: event.meta_key(),
        }
    }

    /// The modifier keys of a mouse event.
    pub(crate) fn of_mouse(event: &MouseEvent) -> Self {
        Self {
            shift: event.shift_key(),
            ctrl: event.ctrl_key(),
            alt: event.alt_key(),
            meta: event.meta_key(),
        }
    }
}

/// Clicks `target` with `modifiers`. Like `click()`, the click still runs
/// the element's own action, such as ticking a checkbox or sending a form.
pub(crate) fn click_with_modifiers(target: &EventTarget, modifiers: Modifiers) {
    dispatch_click(target, modifiers, KEYBOARD_DETAIL, NO_POINTER);
}

/// Clicks `target` with `modifiers` as a mouse gesture would: `detail` 1
/// and the `mouse` pointer type, as Base UI passes for a menu item released
/// after a press on its trigger.
#[allow(dead_code)]
pub(crate) fn click_as_mouse(target: &EventTarget, modifiers: Modifiers) {
    dispatch_click(target, modifiers, MOUSE_DETAIL, MOUSE_POINTER);
}

/// Dispatches the bubbling, cancelable click with its detail and pointer type.
fn dispatch_click(target: &EventTarget, modifiers: Modifiers, detail: i32, pointer_type: &str) {
    let init = PointerEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_composed(true);
    init.set_detail(detail);
    init.set_pointer_type(pointer_type);
    init.set_shift_key(modifiers.shift);
    init.set_ctrl_key(modifiers.ctrl);
    init.set_alt_key(modifiers.alt);
    init.set_meta_key(modifiers.meta);
    let Ok(click) = PointerEvent::new_with_event_init_dict(CLICK, &init) else {
        return;
    };
    let _ = target.dispatch_event(&click);
}
