use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, HtmlInputElement};

pub fn focus_later(selector: String) {
    request_animation_frame(move || {
        let found = document().query_selector(&selector);
        let Ok(Some(found)) = found else {
            return;
        };
        if let Some(input) = found.dyn_ref::<HtmlInputElement>() {
            input.select();
        }
        if let Some(target) = found.dyn_ref::<HtmlElement>() {
            let _ = target.focus();
        }
    });
}

pub fn has_command(event: &ev::KeyboardEvent) -> bool {
    event.ctrl_key() || event.meta_key()
}

pub fn hold_typing(event: &ev::KeyboardEvent) {
    event.stop_propagation();
}
