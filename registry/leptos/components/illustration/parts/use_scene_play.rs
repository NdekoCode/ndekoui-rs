use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

/// The share of a scene that must show for it to move.
const IN_VIEW_SHARE: f64 = 0.3;

/// Whether a scene moves, for the element `node_ref` holds.
#[derive(Clone, Copy)]
pub struct ScenePlay<E: ElementType + 'static> {
    pub node_ref: NodeRef<E>,
    /// True while a visitor can see the scene move: on screen, in a
    /// visible tab, without reduced motion.
    pub is_playing: Signal<bool>,
    /// True under reduced motion: the scene rests on its still frame.
    pub is_still: Signal<bool>,
}

/// An illustration moves only while someone can see it. Everything that
/// loops in a scene hangs on `is_playing`, so nothing runs off screen, in
/// a hidden tab or under reduced motion.
pub fn use_scene_play<E>() -> ScenePlay<E>
where
    E: ElementType + 'static,
    E::Output: JsCast + Clone + 'static,
{
    let node_ref = NodeRef::<E>::new();
    let is_in_view = use_in_view(node_ref, IN_VIEW_SHARE);
    let is_tab_visible = use_document_visible();
    let is_still = use_prefers_reduced_motion();
    let is_playing = Signal::derive(move || {
        let in_view = is_in_view.get();
        let tab_visible = is_tab_visible.get();
        let still = is_still.get();
        let is_on_screen = in_view && tab_visible;
        is_on_screen && !still
    });
    ScenePlay {
        node_ref,
        is_playing,
        is_still,
    }
}
