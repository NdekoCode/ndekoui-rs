//! Whether a background shows. A background sits behind content for as
//! long as the page is open, so everything it runs hangs on this answer.

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

/// A background shows as soon as any part of its box touches the screen.
const ON_SCREEN_SHARE: f64 = 0.0;

/// Whether the host shows: its box touches the screen and the tab is the
/// one looked at. Everything a background runs hangs on it. It is `false`
/// until the page first reports the host on screen.
pub fn use_showing<E>(host: NodeRef<E>) -> Signal<bool>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let is_on_screen = use_in_view(host, ON_SCREEN_SHARE);
    let is_tab_shown = use_document_visible();
    Signal::derive(move || {
        let on_screen = is_on_screen.get();
        let tab_shown = is_tab_shown.get();
        on_screen && tab_shown
    })
}
