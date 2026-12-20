use dioxus::prelude::*;

pub const CANVAS_FRAME: &str = "[data-canvas-frame]";

pub const INSPECTOR_HEADING: &str = "[data-inspector-heading]";

/// Looks the target up inside the template only, once the page has been drawn again. The script
/// runs in the page, since Dioxus desktop runs Rust outside the webview.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// What takes the focus is often drawn by the very change that asks for it: a step that was just
/// added, a sheet that opens. `mark` is the one the template wears; without it nothing is drawn yet.
pub fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// Gives the focus to the card of a step on the canvas.
pub fn focus_node(mark: Option<String>, id: &str) {
    let selector = format!("[data-node=\"{id}\"]");
    focus_later(mark, &selector);
}
