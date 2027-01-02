use gpui::KeyDownEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::page;

pub fn focus_later(selector: String) {
    page::select_on(&selector);
}

pub fn has_command(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    modifiers.control || modifiers.platform
}

pub fn hold_typing(_event: &KeyDownEvent) {
    stop_propagation();
}
