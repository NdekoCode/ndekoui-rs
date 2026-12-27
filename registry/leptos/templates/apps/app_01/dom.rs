use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

pub fn focus_later(selector: &'static str) {
    request_animation_frame(move || {
        let found = document().query_selector(selector);
        let Ok(Some(found)) = found else {
            return;
        };
        let Ok(target) = found.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = target.focus();
    });
}

pub fn key_of(event: &ev::KeyboardEvent) -> String {
    event.key()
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
