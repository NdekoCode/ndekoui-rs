use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

/// The share of the indicator that must show for it to count as on screen.
const IN_VIEW_SHARE: f64 = 0.2;

/// Whether a voice indicator moves, for the element `node_ref` holds.
#[derive(Clone, Copy)]
pub struct PlayWhileSeen<E: ElementType + 'static> {
    pub node_ref: NodeRef<E>,
    /// On screen and in the tab that is shown, for the clocks that keep a
    /// session going under reduced motion.
    pub is_on_screen: Signal<bool>,
    /// On screen, in the tab that is shown, without reduced motion.
    pub is_playing: Signal<bool>,
    /// Reduced motion asks for the still frame.
    pub is_still: Signal<bool>,
}

/// A voice indicator moves only while someone can see it: on screen, in
/// the tab that is shown, without reduced motion.
pub fn use_play_while_seen<E>() -> PlayWhileSeen<E>
where
    E: ElementType + 'static,
    E::Output: JsCast + Clone + 'static,
{
    let node_ref = NodeRef::<E>::new();
    let is_in_view = use_in_view(node_ref, IN_VIEW_SHARE);
    let is_tab_visible = use_document_visible();
    let is_still = use_prefers_reduced_motion();
    let is_on_screen = Signal::derive(move || {
        let in_view = is_in_view.get();
        let tab_visible = is_tab_visible.get();
        in_view && tab_visible
    });
    let is_playing = Signal::derive(move || {
        let on_screen = is_on_screen.get();
        let still = is_still.get();
        on_screen && !still
    });
    PlayWhileSeen {
        node_ref,
        is_on_screen,
        is_playing,
        is_still,
    }
}
