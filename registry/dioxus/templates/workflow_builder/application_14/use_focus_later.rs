use dioxus::prelude::*;

pub const CANVAS_FRAME: &str = "[data-canvas-frame]";

pub const INSPECTOR_HEADING: &str = "[data-inspector-heading]";

const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

pub fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

pub fn focus_node(mark: Option<String>, id: &str) {
    let selector = format!("[data-node=\"{id}\"]");
    focus_later(mark, &selector);
}
