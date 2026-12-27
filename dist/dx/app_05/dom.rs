use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

const FOCUS: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => document.querySelector(selector)?.focus());
"#;

const CAPTURE: &str = r#"
const pointer = await dioxus.recv();
try {
  document.querySelector("[data-time-grid]")?.setPointerCapture(pointer);
} catch (error) {}
"#;

pub fn focus_later(selector: impl Into<String>) {
    let selector = selector.into();
    let script = document::eval(FOCUS);
    let _ = script.send(selector);
}

pub fn capture_pointer(event: &PointerEvent) {
    let script = document::eval(CAPTURE);
    let _ = script.send(event.pointer_id());
}

pub fn is_main_press(event: &PointerEvent) -> bool {
    event.trigger_button() == Some(MouseButton::Primary)
}

pub fn is_mouse(event: &PointerEvent) -> bool {
    event.pointer_type() == "mouse"
}

pub fn place_of(event: &PointerEvent) -> (f64, f64) {
    let place = event.client_coordinates();
    (place.x, place.y)
}

pub fn has_command(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    modifiers.ctrl() || modifiers.meta()
}

pub fn hold_typing(event: &KeyboardEvent) {
    let is_escape = event.key() == Key::Escape;
    if !is_escape {
        event.stop_propagation();
    }
}
