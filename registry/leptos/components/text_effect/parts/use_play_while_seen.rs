use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

/// The effect counts as on screen as soon as any part of it shows.
const ON_SCREEN_SHARE: f64 = 0.0;

/// Whether a text effect plays, for the element `node_ref` holds.
#[derive(Clone, Copy)]
pub struct PlayWhileSeen<E: ElementType + 'static> {
    pub node_ref: NodeRef<E>,
    /// On screen, in the tab that is shown, without reduced motion.
    pub is_playing: Signal<bool>,
    /// Reduced motion asks for the still frame, which must read as the
    /// finished text.
    pub is_still: Signal<bool>,
}

/// A text effect plays only while someone can see it: on screen, in the
/// tab that is shown, without reduced motion. Everything that repeats
/// hangs on `is_playing`.
pub fn use_play_while_seen<E>() -> PlayWhileSeen<E>
where
    E: ElementType + 'static,
    E::Output: JsCast + Clone + 'static,
{
    let node_ref = NodeRef::<E>::new();
    let is_in_view = use_in_view(node_ref, ON_SCREEN_SHARE);
    let is_tab_visible = use_document_visible();
    let is_still = use_prefers_reduced_motion();
    let is_playing = Signal::derive(move || {
        let in_view = is_in_view.get();
        let tab_visible = is_tab_visible.get();
        let still = is_still.get();
        let is_on_screen = in_view && tab_visible;
        is_on_screen && !still
    });
    PlayWhileSeen {
        node_ref,
        is_playing,
        is_still,
    }
}
