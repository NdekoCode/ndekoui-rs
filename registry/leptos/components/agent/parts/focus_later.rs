use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};

/// Moves focus once the page has drawn the change that moved, replaced or
/// removed the focused control: to the element of `root` that `selector`
/// finds.
pub fn focus_later(root: Option<Element>, selector: String) {
    request_animation_frame(move || {
        let Some(root) = root else {
            return;
        };
        let Ok(Some(target)) = root.query_selector(&selector) else {
            return;
        };
        let Ok(target) = target.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = target.focus();
    });
}
