use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

use super::loops::{LoopSpec, cancel_all, hold_or_play, land_all, start_loops};

const ON_SCREEN_SHARE: f64 = 0.0;

#[derive(Clone, Copy)]
pub struct LoopGate {
    pub node_ref: NodeRef<Span>,
    pub can_loop: Signal<bool>,
    pub is_playing: Signal<bool>,
    pub is_still: Signal<bool>,
}

pub fn use_loop_gate(is_running: Signal<bool>) -> LoopGate {
    let node_ref = NodeRef::<Span>::new();
    let is_in_view = use_in_view(node_ref, ON_SCREEN_SHARE);
    let is_tab_visible = use_document_visible();
    let is_still = use_prefers_reduced_motion();
    let can_loop = Signal::derive(move || {
        let runs = is_running.get();
        let still = is_still.get();
        runs && !still
    });
    let is_playing = Signal::derive(move || {
        let loops = can_loop.get();
        let in_view = is_in_view.get();
        let tab_shown = is_tab_visible.get();
        let is_on_screen = in_view && tab_shown;
        loops && is_on_screen
    });
    LoopGate {
        node_ref,
        can_loop,
        is_playing,
        is_still,
    }
}

pub fn use_loops(
    root: NodeRef<Span>,
    can_loop: Signal<bool>,
    is_playing: Signal<bool>,
    specs_of: impl Fn() -> Vec<LoopSpec> + Send + Sync + 'static,
) {
    let is_still = use_prefers_reduced_motion();
    let running = StoredValue::new_local(Vec::<JsValue>::new());
    Effect::new(move |_| {
        let loops = can_loop.get();
        let element = root.get();
        let stopped = running.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        let still = is_still.get_untracked();
        finish(&stopped, !still);
        if !loops {
            return;
        }
        let Some(element) = element else {
            return;
        };
        let specs = specs_of();
        let started = start_loops(&element, &specs);
        let playing = is_playing.get_untracked();
        hold_or_play(&started, playing);
        running.set_value(started);
    });
    Effect::new(move |_| {
        let playing = is_playing.get();
        running.with_value(|animations| hold_or_play(animations, playing));
    });
    on_cleanup(move || {
        let stopped = running.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        cancel_all(&stopped);
    });
}

fn finish(animations: &[JsValue], can_glide: bool) {
    if !can_glide {
        cancel_all(animations);
        return;
    }
    land_all(animations);
}
