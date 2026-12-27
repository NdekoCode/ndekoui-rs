use std::time::Duration;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FocusOptions, HtmlElement};

// NOTE: the wait lets a menu or a sheet finish closing and give its focus back.
const SETTLE: Duration = Duration::from_millis(250);

fn is_reachable(element: &HtmlElement) -> bool {
    let has_box = element.offset_width() > 0;
    let is_off = element.matches(":disabled").unwrap_or_default();
    let behind = element.closest("[inert]").unwrap_or_default();
    let is_usable = !is_off && behind.is_none();
    has_box && is_usable
}

fn is_focus_kept() -> bool {
    let Some(active) = document().active_element() else {
        return false;
    };
    let is_nowhere = active.tag_name() == "BODY";
    if is_nowhere {
        return false;
    }
    let Ok(active) = active.dyn_into::<HtmlElement>() else {
        return false;
    };
    is_reachable(&active)
}

fn landing_at(selector: &str) -> Option<HtmlElement> {
    let found = document().query_selector(selector).ok()?;
    let element = found?.dyn_into::<HtmlElement>().ok()?;
    is_reachable(&element).then_some(element)
}

pub fn keep_focus(mut landings: Vec<String>) {
    landings.push("main".to_string());
    set_timeout(
        move || {
            if is_focus_kept() {
                return;
            }
            let target = landings.iter().find_map(|selector| landing_at(selector));
            let Some(target) = target else {
                return;
            };
            let is_main = target.matches("main").unwrap_or_default();
            let options = FocusOptions::new();
            options.set_prevent_scroll(is_main);
            let _ = target.focus_with_options(&options);
        },
        SETTLE,
    );
}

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
