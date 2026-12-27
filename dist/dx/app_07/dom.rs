use dioxus::prelude::*;

const FOCUS: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => {
  const target = document.querySelector(selector);
  target?.focus();
  target?.select?.();
});
"#;

pub fn focus_later(selector: String) {
    let script = document::eval(FOCUS);
    let _ = script.send(selector);
}

pub fn has_command(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    modifiers.ctrl() || modifiers.meta()
}

pub fn hold_typing(event: &KeyboardEvent) {
    event.stop_propagation();
}
