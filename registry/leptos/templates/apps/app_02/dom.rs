use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, HtmlTextAreaElement};

#[derive(Clone, Copy, PartialEq)]
pub enum Caret {
    Kept,
    Start,
    End,
}

fn place_caret(target: &HtmlElement, caret: Caret) {
    let Some(field) = target.dyn_ref::<HtmlTextAreaElement>() else {
        return;
    };
    let place = match caret {
        Caret::Kept => return,
        Caret::Start => 0,
        Caret::End => field.value().encode_utf16().count() as u32,
    };
    let _ = field.set_selection_range(place, place);
}

pub fn focus_later(selector: String, caret: Caret) {
    request_animation_frame(move || {
        let found = document().query_selector(&selector);
        let Ok(Some(found)) = found else {
            return;
        };
        let Ok(target) = found.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = target.focus();
        place_caret(&target, caret);
    });
}

pub fn block_field(id: u32) -> String {
    format!("[data-block-field=\"{id}\"]")
}

pub fn with_caret(event: &ev::KeyboardEvent, then: impl FnOnce(usize) + 'static) {
    let field = event_target::<HtmlTextAreaElement>(event);
    request_animation_frame(move || {
        let caret = field.selection_start().ok().flatten();
        then(caret.unwrap_or(0) as usize);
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
