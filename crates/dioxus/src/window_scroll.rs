//! The window's scroll position, set as `window.scrollTo({ top, behavior })`
//! sets it, through `document::eval` so it works wherever Dioxus runs Rust.

use dioxus::prelude::*;

/// Receives the top offset, then the behaviour, and scrolls the window.
const SCROLL_WINDOW_TO: &str = r#"
const top = await dioxus.recv();
const behavior = await dioxus.recv();
window.scrollTo({ top, behavior });
"#;

/// Scrolls the window to `top` pixels from the top of the page, as
/// `window.scrollTo({ top, behavior })`. `behavior` is a `ScrollBehavior`
/// text: `"smooth"`, `"instant"` or `"auto"`. Call it from an event
/// handler.
pub fn scroll_window_to(top: f64, behavior: &str) {
    let scroll = document::eval(SCROLL_WINDOW_TO);
    let sent_top = scroll.send(top);
    if sent_top.is_err() {
        return;
    }
    let _ = scroll.send(behavior.to_string());
}
