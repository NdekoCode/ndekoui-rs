use dioxus::prelude::*;

const FOCUS: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => document.querySelector(selector)?.focus());
"#;

pub fn focus_later(selector: &'static str) {
    let script = document::eval(FOCUS);
    let _ = script.send(selector);
}

pub fn key_of(event: &KeyboardEvent) -> String {
    event.key().to_string()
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
