//! Single-letter shortcuts of the review group, as its `keys`.

use leptos::ev;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, HtmlElement, Node};

const FIELD_SELECTOR: &str = r#"input, textarea, select, [contenteditable="true"]"#;

fn is_typing_target(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Ok(element) = target.dyn_into::<HtmlElement>() else {
        return false;
    };
    let matched = element.matches(FIELD_SELECTOR);
    let is_field = matched.unwrap_or(false);
    is_field || element.is_content_editable()
}

fn has_modifier_key(event: &ev::KeyboardEvent) -> bool {
    let has_command = event.meta_key() || event.ctrl_key();
    has_command || event.alt_key()
}

fn node_of(target: Option<EventTarget>) -> Option<Node> {
    let target = target?;
    target.dyn_into::<Node>().ok()
}

/// Keydown that started inside this element, not in a menu or popover
/// portalled out of it.
fn is_own_key(event: &ev::KeyboardEvent) -> bool {
    let Some(target) = node_of(event.target()) else {
        return false;
    };
    let Some(current) = node_of(event.current_target()) else {
        return false;
    };
    current.contains(Some(&target))
}

/// Single-letter shortcuts act only while focus is inside the piece, never
/// while a field takes the typing and never with a modifier held, so they
/// cannot steal a browser or system shortcut.
pub fn is_shortcut_key(event: &ev::KeyboardEvent) -> bool {
    let is_typing = is_typing_target(event.target());
    let has_modifier = has_modifier_key(event);
    let is_own = is_own_key(event);
    let is_blocked = is_typing || has_modifier;
    is_own && !is_blocked
}
