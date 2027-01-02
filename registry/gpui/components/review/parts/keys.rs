use gpui::KeyDownEvent;

fn has_modifier_key(event: &KeyDownEvent) -> bool {
    let pressed = event.keystroke.modifiers;
    let has_command = pressed.platform || pressed.control;
    has_command || pressed.alt
}

pub fn is_shortcut_key(event: &KeyDownEvent) -> bool {
    let has_modifier = has_modifier_key(event);
    !has_modifier
}
