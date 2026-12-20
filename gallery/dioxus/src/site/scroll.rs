//! The jump to the part of a page its address names.

use dioxus::prelude::*;

/// Brings the element whose id it receives into view, when the page has it.
const SCROLL_TO_TARGET: &str = r#"
const id = await dioxus.recv();
const target = document.getElementById(id);
target?.scrollIntoView();
"#;

/// The fragment of `route`, such as `button` in `/kit#button`, when it names
/// something.
fn fragment_of(route: &str) -> Option<&str> {
    let (_, fragment) = route.split_once('#')?;
    if fragment.is_empty() {
        return None;
    }
    Some(fragment)
}

async fn scroll_to_target(id: String) {
    let scroll = document::eval(SCROLL_TO_TARGET);
    let _ = scroll.send(id);
    let _ = scroll.await;
}

/// Brings the element that the address names, as in `/kit#button`, into
/// view. The browser makes that jump itself when the page loads, before the
/// gallery draws its content, so a page makes it once the content exists, as
/// the site gets it from the browser.
pub fn use_scroll_to_named_target() {
    // Dioxus's history holds the address wherever the gallery runs, and its
    // effects run once the content is on the page.
    let route = history().current_route();
    let named_target = fragment_of(&route);
    let named_target = named_target.map(String::from);
    use_effect(move || {
        let Some(id) = named_target.clone() else {
            return;
        };
        spawn(scroll_to_target(id));
    });
}
