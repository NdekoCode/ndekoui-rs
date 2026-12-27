use dioxus::prelude::*;

const FOCUS: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => document.querySelector(selector)?.focus());
"#;

pub fn focus_later(selector: String) {
    let script = document::eval(FOCUS);
    let _ = script.send(selector);
}
