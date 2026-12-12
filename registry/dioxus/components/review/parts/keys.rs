//! Single-letter shortcuts of the review group, as its `keys`.
//!
//! A Dioxus key event carries no target, so only the modifiers are
//! checked. That matches React for review-11, whose piece holds no field
//! and portals no menu: a key reaching its root always started on one of
//! its own controls. A piece with a field or a portalled menu needs the
//! typing and own-key tests added before it reads these keys.

use dioxus::prelude::*;

fn has_modifier_key(event: &KeyboardEvent) -> bool {
    let pressed = event.modifiers();
    let has_command = pressed.meta() || pressed.ctrl();
    has_command || pressed.alt()
}

/// Single-letter shortcuts never act with a modifier held, so they cannot
/// steal a browser or system shortcut.
pub fn is_shortcut_key(event: &KeyboardEvent) -> bool {
    let has_modifier = has_modifier_key(event);
    !has_modifier
}
