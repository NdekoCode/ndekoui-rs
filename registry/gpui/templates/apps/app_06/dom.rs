use gpui::KeyDownEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

pub fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

pub fn is_main_press(event: &PointerEvent) -> bool {
    event.trigger_button() == Some(MouseButton::Left)
}

pub fn has_shift(event: &PointerEvent) -> bool {
    event.modifiers().shift
}

pub fn place_of(event: &PointerEvent) -> (f64, f64) {
    let place = event.client_coordinates();
    (place.x, place.y)
}

pub fn place_inside(event: &PointerEvent) -> (f64, f64) {
    let place = event.element_coordinates();
    (place.x, place.y)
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
