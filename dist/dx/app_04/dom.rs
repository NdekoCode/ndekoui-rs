use dioxus::prelude::*;

const FOCUS: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => document.querySelector(selector)?.focus());
"#;

const REVEAL: &str = r#"
const [selector, behavior] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(selector)?.scrollIntoView({ block: "nearest", behavior });
});
"#;

pub fn focus_later(selector: &'static str) {
    let script = document::eval(FOCUS);
    let _ = script.send(selector);
}

pub fn reveal_later(selector: String, is_calm: bool) {
    let mut behavior = "smooth";
    if is_calm {
        behavior = "auto";
    }
    let script = document::eval(REVEAL);
    let _ = script.send((selector, behavior));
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
