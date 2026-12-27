use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, ScrollBehavior, ScrollToOptions};

const LINE_MARGIN_PX: f64 = 96.0;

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
        let Some(list) = target.closest(".overflow-y-auto").ok().flatten() else {
            return;
        };
        let line = target.get_bounding_client_rect();
        let frame = list.get_bounding_client_rect();
        let above = f64::min(line.top() - LINE_MARGIN_PX - frame.top(), 0.0);
        let below = f64::max(line.bottom() + LINE_MARGIN_PX - frame.bottom(), 0.0);
        let options = ScrollToOptions::new();
        options.set_top(above + below);
        options.set_behavior(behavior);
        list.scroll_by_with_scroll_to_options(&options);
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
