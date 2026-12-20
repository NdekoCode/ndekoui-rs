//! The client whose steps the page shows, as
//! `app/mcp/_components/client-choice.tsx` picks it.

use std::time::Duration;

use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;
use web_sys::wasm_bindgen::JsCast;
use web_sys::{
    FocusOptions, HtmlElement, ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition,
};

use super::content::{SETUP_SECTION_ID, client_tab_id_of, requested_client_id};

/// Leaves the browser time to place the page on arrival, which would undo
/// the scroll to the steps.
const ARRIVAL_DELAY: Duration = Duration::from_millis(300);

fn scroll_behaviour_of(reduces_motion: bool) -> ScrollBehavior {
    if reduces_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn scroll_to_steps(reduces_motion: bool) {
    let Some(section) = document().get_element_by_id(SETUP_SECTION_ID) else {
        return;
    };
    let options = ScrollIntoViewOptions::new();
    options.set_behavior(scroll_behaviour_of(reduces_motion));
    options.set_block(ScrollLogicalPosition::Start);
    section.scroll_into_view_with_scroll_into_view_options(&options);
}

fn focus_tab_of(client_id: &str) {
    let tab_id = client_tab_id_of(client_id);
    let Some(tab) = document().get_element_by_id(&tab_id) else {
        return;
    };
    let Ok(tab) = tab.dyn_into::<HtmlElement>() else {
        return;
    };
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = tab.focus_with_options(&options);
}

/// Selects a client and brings its steps into view.
pub fn show_client(chosen: RwSignal<String>, client_id: &str, reduces_motion: bool) {
    chosen.set(client_id.to_string());
    scroll_to_steps(reduces_motion);
    focus_tab_of(client_id);
}

/// Shows the client the address names, as in `?client=cursor`, once the page
/// has arrived.
pub fn show_requested_client(chosen: RwSignal<String>) {
    let reduces_motion = use_prefers_reduced_motion();
    let search = window().location().search().unwrap_or_default();
    let Some(client_id) = requested_client_id(&search) else {
        return;
    };
    let show = move || show_client(chosen, client_id, reduces_motion.get_untracked());
    let Ok(timer) = set_timeout_with_handle(show, ARRIVAL_DELAY) else {
        return;
    };
    on_cleanup(move || timer.clear());
}
