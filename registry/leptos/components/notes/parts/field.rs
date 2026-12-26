#![allow(dead_code, reason = "an item uses only some of the helpers")]

use std::cell::Cell;
use std::rc::Rc;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, HtmlInputElement, HtmlTextAreaElement};

fn field_of(id: &str) -> Option<HtmlTextAreaElement> {
    let element = document().get_element_by_id(id)?;
    element.dyn_into::<HtmlTextAreaElement>().ok()
}

fn focus(id: &str) {
    let found = document().get_element_by_id(id);
    let element = found.and_then(|element| element.dyn_into::<HtmlElement>().ok());
    if let Some(element) = element {
        let _ = element.focus();
    }
}

fn place_caret(id: &str, start: u32, end: u32) {
    if let Some(field) = field_of(id) {
        let _ = field.set_selection_range(start, end);
        return;
    }
    let found = document().get_element_by_id(id);
    let input = found.and_then(|element| element.dyn_into::<HtmlInputElement>().ok());
    if let Some(input) = input {
        let _ = input.set_selection_range(start, end);
    }
}

pub fn with_selection(id: &str, then: impl FnOnce(usize, usize) + 'static) {
    let Some(field) = field_of(id) else {
        return;
    };
    let start = field.selection_start().ok().flatten().unwrap_or(0);
    let end = field.selection_end().ok().flatten().unwrap_or(start);
    then(start as usize, end as usize);
}

pub fn select_range(id: &str, start: usize, end: usize) {
    let id = id.to_string();
    let has_typed = Rc::new(Cell::new(false));
    let typed = Rc::clone(&has_typed);
    let typing = window_event_listener(ev::input, move |_| typed.set(true));
    request_animation_frame(move || {
        typing.remove();
        if has_typed.get() {
            return;
        }
        focus(&id);
        place_caret(&id, start as u32, end as u32);
    });
}

pub fn scroll_to(id: &str) {
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let options = leptos::web_sys::ScrollIntoViewOptions::new();
    options.set_block(leptos::web_sys::ScrollLogicalPosition::Nearest);
    options.set_behavior(leptos::web_sys::ScrollBehavior::Smooth);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}
