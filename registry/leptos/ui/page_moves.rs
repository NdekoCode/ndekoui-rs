#![allow(dead_code, reason = "an item uses only some of the helpers")]

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, ScrollBehavior, ScrollToOptions};

const CALM_QUERY: &str = "(prefers-reduced-motion: reduce)";

fn element_of(id: &str) -> Option<Element> {
    document().get_element_by_id(id)
}

fn wants_calm() -> bool {
    let query = window().match_media(CALM_QUERY).ok().flatten();
    query.is_some_and(|query| query.matches())
}

fn reveal(box_id: &str, id: &str, gap: f64) -> Option<()> {
    let frame_element = element_of(box_id)?;
    let target = element_of(id)?;
    let frame = frame_element.get_bounding_client_rect();
    let place = target.get_bounding_client_rect();
    let above = place.top() - gap - frame.top();
    let below = place.bottom() + gap - frame.bottom();
    let top = f64::from(frame_element.scroll_top());
    if above < 0.0 {
        frame_element.set_scroll_top((top + above) as i32);
    } else if below > 0.0 {
        frame_element.set_scroll_top((top + below).ceil() as i32);
    }
    Some(())
}

fn glide_to(box_id: &str, id: &str, gap: f64) -> Option<()> {
    let frame = element_of(box_id)?;
    let target = element_of(id)?;
    let target_top = target.get_bounding_client_rect().top();
    let offset = target_top - frame.get_bounding_client_rect().top();
    let options = ScrollToOptions::new();
    options.set_top(f64::from(frame.scroll_top()) + offset - gap);
    let mut behavior = ScrollBehavior::Smooth;
    if wants_calm() {
        behavior = ScrollBehavior::Instant;
    }
    options.set_behavior(behavior);
    frame.scroll_to_with_scroll_to_options(&options);
    Some(())
}

pub fn focus_on(id: &str) {
    let id = id.to_string();
    request_animation_frame(move || {
        let found = element_of(&id);
        let element = found.and_then(|element| element.dyn_into::<HtmlElement>().ok());
        if let Some(element) = element {
            let _ = element.focus();
        }
    });
}

pub fn reveal_in(box_id: &str, id: &str, gap: f64) {
    let box_id = box_id.to_string();
    let id = id.to_string();
    request_animation_frame(move || {
        reveal(&box_id, &id, gap);
    });
}

pub fn scroll_to_start(box_id: &str, id: &str, gap: f64) {
    glide_to(box_id, id, gap);
}
