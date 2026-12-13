use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::hooks::use_agent_run::use_document_visible;

/// Any part of the element counts.
const ON_SCREEN_SHARE: f64 = 0.0;

/// Whether some of the element is on screen in the tab that is shown, as
/// `useInView` and `useDocumentVisible` together read it. It is false
/// until the page first reports the element on screen.
pub fn use_on_screen(node: NodeRef<Div>) -> Signal<bool> {
    let is_in_view = use_in_view(node, ON_SCREEN_SHARE);
    let is_tab_visible = use_document_visible();
    Signal::derive(move || {
        let in_view = is_in_view.get();
        let tab_visible = is_tab_visible.get();
        in_view && tab_visible
    })
}
