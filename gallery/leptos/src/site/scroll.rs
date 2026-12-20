//! The jump to the part of a page its address names.

use leptos::prelude::*;

/// Brings the element that the address names, as in `/kit#button`, into
/// view. The browser makes that jump itself when the page loads, before the
/// gallery draws its content, so a page makes it once the content exists, as
/// the site gets it from the browser.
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
