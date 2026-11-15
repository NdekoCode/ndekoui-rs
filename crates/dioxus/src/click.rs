//! The click a part makes for the user, as Base UI's
//! `dispatchClickWithModifiers` makes it: a `PointerEvent` that bubbles,
//! with no pointer type, a `detail` of 0, and the modifier keys of the event
//! that caused it. A script dispatches it, since Dioxus desktop and mobile
//! run Rust outside the webview.

use dioxus::prelude::*;

/// Dispatches a click on the focused element, with the modifier keys of the
/// key event, as Base UI does: a click a keyboard makes has no pointer type
/// and a `detail` of 0. The four values arrive in order.
const CLICK_FOCUSED: &str = r#"
const [shiftKey, ctrlKey, altKey, metaKey] = await dioxus.recv();
const target = document.activeElement;
if (target) {
  const init = { bubbles: true, cancelable: true, composed: true, detail: 0, pointerType: "", shiftKey, ctrlKey, altKey, metaKey };
  target.dispatchEvent(new PointerEvent("click", init));
}
"#;

/// Clicks the focused element with the modifier keys of the key event.
pub(crate) fn click_focused(event: &KeyboardEvent) {
    let modifiers = event.modifiers();
    let pressed = [
        modifiers.shift(),
        modifiers.ctrl(),
        modifiers.alt(),
        modifiers.meta(),
    ];
    let script = document::eval(CLICK_FOCUSED);
    let _ = script.send(pressed);
}
