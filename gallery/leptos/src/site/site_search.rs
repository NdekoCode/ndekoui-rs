//! The search of the site, as `app/_site/site-search` draws it: a field in
//! the bar, or its icon on a narrow screen, that opens a palette over the
//! page. ⌘K or Ctrl+K opens and closes it from anywhere, and `/` opens it
//! while nothing is being typed.

mod recent_searches;
#[path = "../../../shared/site_search/search_copy.rs"]
mod search_copy;
#[path = "../../../shared/site_search/search_index.rs"]
mod search_index;
#[path = "../../../shared/site_search/search_keys.rs"]
mod search_keys;
#[path = "../../../shared/site_search/search_kinds.rs"]
mod search_kinds;
mod search_palette;
mod search_results;
#[path = "../../../shared/site_search/search_score.rs"]
mod search_score;
#[path = "../../../shared/site_search/search_sections.rs"]
mod search_sections;
mod search_trigger;

use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent};

use self::search_palette::SearchPalette;
use self::search_trigger::{SearchField, SearchIconButton};

const FIELDS: &str = "input, textarea, select";

fn is_typing_target(event: &KeyboardEvent) -> bool {
    let target = event.target();
    let element = target.and_then(|target| target.dyn_into::<HtmlElement>().ok());
    let Some(element) = element else {
        return false;
    };
    let is_field = element.matches(FIELDS).unwrap_or(false);
    is_field || element.is_content_editable()
}

fn is_toggle_shortcut(event: &KeyboardEvent) -> bool {
    let is_k_key = event.key().eq_ignore_ascii_case("k");
    let has_command = event.meta_key() || event.ctrl_key();
    let has_other_modifier = event.alt_key() || event.shift_key();
    let is_plain_command = has_command && !has_other_modifier;
    is_k_key && is_plain_command
}

fn is_slash_shortcut(event: &KeyboardEvent) -> bool {
    let is_slash = event.key() == "/";
    let has_command = event.meta_key() || event.ctrl_key();
    let has_modifier = has_command || event.alt_key();
    let is_busy = has_modifier || is_typing_target(event);
    is_slash && !is_busy
}

#[component]
pub fn SiteSearch() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let on_open = Callback::new(move |()| is_open.set(true));

    let follow_shortcuts = move |event: KeyboardEvent| {
        if event.repeat() {
            return;
        }
        if is_toggle_shortcut(&event) {
            event.prevent_default();
            is_open.update(|is_open| *is_open = !*is_open);
            return;
        }
        if is_slash_shortcut(&event) {
            event.prevent_default();
            is_open.set(true);
        }
    };
    let listener = window_event_listener(ev::keydown, follow_shortcuts);
    on_cleanup(move || listener.remove());

    view! {
        <SearchField on_open />
        <SearchIconButton on_open />
        <SearchPalette is_open />
    }
}
