use dioxus::prelude::*;

fn has_modifier_key(event: &KeyboardEvent) -> bool {
    let pressed = event.modifiers();
    let has_command = pressed.meta() || pressed.ctrl();
    has_command || pressed.alt()
}

pub fn is_shortcut_key(event: &KeyboardEvent) -> bool {
    let has_modifier = has_modifier_key(event);
    !has_modifier
}
