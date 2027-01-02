use gpui::KeyDownEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::{html, page};

pub fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

pub fn reveal_later(selector: String, is_calm: bool) {
    let mut behavior = "smooth";
    if is_calm {
        behavior = "auto";
    }
    reveal_script(&selector, behavior);
}

pub fn has_command(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    modifiers.control || modifiers.platform
}

pub fn hold_typing(event: &KeyDownEvent) {
    let is_escape = html::key_of(&event) == WebKey::Escape;
    if !is_escape {
        stop_propagation();
    }
}

fn reveal_script(selector: &str, _: &str) {
    page::reveal_on(selector);
}
