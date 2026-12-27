use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{
    Element, HtmlElement, ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition,
};

fn find(selector: &str) -> Option<Element> {
    document().query_selector(selector).ok().flatten()
}

pub fn focus_later(selector: &'static str) {
    request_animation_frame(move || {
        let found = find(selector);
        let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
        if let Some(target) = target {
            let _ = target.focus();
        }
    });
}

pub fn reveal_later(selector: String, is_calm: bool) {
    let mut behavior = ScrollBehavior::Smooth;
    if is_calm {
        behavior = ScrollBehavior::Auto;
    }
    request_animation_frame(move || {
        let Some(target) = find(&selector) else {
            return;
        };
        let options = ScrollIntoViewOptions::new();
        options.set_block(ScrollLogicalPosition::Nearest);
        options.set_behavior(behavior);
        target.scroll_into_view_with_scroll_into_view_options(&options);
    });
}

pub fn has_command(event: &ev::KeyboardEvent) -> bool {
    event.ctrl_key() || event.meta_key()
}

pub fn hold_typing(event: &ev::KeyboardEvent) {
    let is_escape = event.key() == "Escape";
    if !is_escape {
        event.stop_propagation();
    }
}
