use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

const IN_VIEW_SHARE: f64 = 0.3;

#[derive(Clone, Copy)]
pub struct ScenePlay<E: ElementType + 'static> {
    pub node_ref: NodeRef<E>,
    pub is_playing: Signal<bool>,
    pub is_still: Signal<bool>,
}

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
