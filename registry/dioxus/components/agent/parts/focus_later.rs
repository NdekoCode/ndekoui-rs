use dioxus::prelude::*;

const FOCUS_LATER: &str = r#"const selector = await dioxus.recv();
requestAnimationFrame(() => {
  const target = document.querySelector(selector);
  target?.focus();
});"#;

pub fn focus_later(selector: String) {
    let script = document::eval(FOCUS_LATER);
    let _ = script.send(selector);
}
