use leptos::prelude::*;
use web_sys::{ScrollBehavior, ScrollIntoViewOptions};

pub fn scroll_to_named_target() {
    let location = window().location();
    let hash = location.hash().unwrap_or_default();
    let Some(id) = hash.strip_prefix('#') else {
        return;
    };
    let Some(target) = document().get_element_by_id(id) else {
        return;
    };
    let options = ScrollIntoViewOptions::new();
    options.set_behavior(ScrollBehavior::Instant);
    target.scroll_into_view_with_scroll_into_view_options(&options);
}
