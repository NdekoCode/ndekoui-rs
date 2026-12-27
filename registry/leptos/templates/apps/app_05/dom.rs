use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

pub fn focus_later(selector: impl Into<String>) {
    let selector = selector.into();
    request_animation_frame(move || {
        let found = document().query_selector(&selector);
        let Ok(Some(found)) = found else {
            return;
        };
        let Ok(target) = found.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = target.focus();
    });
}

pub fn capture_pointer(event: &ev::PointerEvent) {
    let grid = document().query_selector("[data-time-grid]");
    if let Ok(Some(grid)) = grid {
        let _ = grid.set_pointer_capture(event.pointer_id());
    }
}

pub fn is_main_press(event: &ev::PointerEvent) -> bool {
    event.button() == 0
}

pub fn is_mouse(event: &ev::PointerEvent) -> bool {
    event.pointer_type() == "mouse"
}

pub fn place_of(event: &ev::PointerEvent) -> (f64, f64) {
    let x = f64::from(event.client_x());
    let y = f64::from(event.client_y());
    (x, y)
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
