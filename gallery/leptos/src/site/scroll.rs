use leptos::prelude::*;

pub fn scroll_to_named_target() {
    let location = window().location();
    let hash = location.hash().unwrap_or_default();
    let Some(id) = hash.strip_prefix('#') else {
        return;
    };
    let Some(target) = document().get_element_by_id(id) else {
        return;
    };
    target.scroll_into_view();
}
