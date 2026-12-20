use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

pub const CANVAS_FRAME: &str = "[data-canvas-frame]";

pub const INSPECTOR_HEADING: &str = "[data-inspector-heading]";

fn found_in(root: NodeRef<Div>, selector: &str) -> Option<HtmlElement> {
    let root = root.get_untracked()?;
    let found = root.query_selector(selector).ok()?;
    let target = found?;
    target.dyn_into::<HtmlElement>().ok()
}

/// What takes the focus is often drawn by the very change that asks for it: a step that was just
/// added, a sheet that opens. It is looked up once the page has been drawn again, inside the template only.
pub fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || {
        let Some(target) = found_in(root, &selector) else {
            return;
        };
        let _ = target.focus();
    });
}

pub fn focus_node(root: NodeRef<Div>, id: &str) {
    let selector = format!("[data-node=\"{id}\"]");
    focus_later(root, selector);
}
