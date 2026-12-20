use dioxus::prelude::*;

/// Focuses the element the selector finds, once the page has drawn.
const FOCUS_LATER: &str = r#"const selector = await dioxus.recv();
requestAnimationFrame(() => {
  const target = document.querySelector(selector);
  target?.focus();
});"#;

/// Moves focus once the page has drawn the change that moved, replaced or
/// removed the focused control: to the element `selector` finds. Rust sees
/// no element here, so the selector names its target on the whole page.
pub fn focus_later(selector: String) {
    let script = document::eval(FOCUS_LATER);
    let _ = script.send(selector);
}
