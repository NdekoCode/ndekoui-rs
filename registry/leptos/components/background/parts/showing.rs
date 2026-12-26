use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

const ON_SCREEN_SHARE: f64 = 0.0;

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
