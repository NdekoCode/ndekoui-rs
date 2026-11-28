//! Plays an endless keyframe loop on an element with the Web Animations
//! API, as motion's `animate` keyframes with `repeat: Infinity` do. The
//! element's inline style stays the render's. When the plan changes, the
//! loop it played stops and the new one starts from its first keyframe.
//!
//! ```ignore
//! let should_reduce_motion = use_prefers_reduced_motion();
//! let plan = Signal::derive(move || plan_of(should_reduce_motion.get()));
//! let looped = use_keyframe_loop(plan);
//! view! { <span node_ref=looped /> }
//! ```

use js_sys::{Array, Object};
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsValue;
use ndekoui_core::motion::LoopTrack;
pub use ndekoui_core::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue};
use web_sys::Element;

use super::slide::method_of;
use super::travel::{set_number, set_text};

const ANIMATE: &str = "animate";
const CANCEL: &str = "cancel";
const EASING: &str = "easing";
/// The first keyframe holds through the delay, the last one never shows.
const FILL_BOTH: &str = "both";

/// The element that loops: hand it to its `node_ref`.
#[derive(Clone, Copy)]
pub struct KeyframeLoopNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for KeyframeLoopNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// Plays `plan` on the element once it is in the page, and plays it again
/// from the start each time it changes. Nothing plays on the server.
pub fn use_keyframe_loop(plan: Signal<KeyframeLoop>) -> KeyframeLoopNode {
    let element = RwSignal::new_local(None);
    let playing = StoredValue::new_local(Vec::<JsValue>::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let plan = plan.get();
        let element: Option<Element> = element.get();
        let stopped = playing.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        cancel_all(&stopped);
        let Some(element) = element else {
            return;
        };
        let started = play(&element, &plan);
        playing.set_value(started);
    });
    KeyframeLoopNode { element }
}

/// Starts each track of the plan, and gives back the animations that play.
fn play(element: &Element, plan: &KeyframeLoop) -> Vec<JsValue> {
    let mut started = Vec::new();
    for track in &plan.tracks {
        let animation = animate(element, track);
        if let Some(animation) = animation {
            started.push(animation);
        }
    }
    started
}

/// Plays one track forever. It is `None` when the engine refuses it, or
/// has no such API.
fn animate(element: &Element, track: &LoopTrack) -> Option<JsValue> {
    let keyframes = keyframes_of(track);
    let options = Object::new();
    set_number(&options, "duration", track.duration_ms);
    set_number(&options, "delay", track.delay_ms);
    set_text(&options, EASING, &track.easing);
    set_text(&options, "fill", FILL_BOTH);
    set_number(&options, "iterations", f64::INFINITY);
    let method = method_of(element, ANIMATE)?;
    let played = method.call2(element, &keyframes, &options);
    played.ok()
}

fn keyframes_of(track: &LoopTrack) -> Array {
    let keyframes = Array::new();
    for value in &track.values {
        let keyframe = Object::new();
        set_text(&keyframe, track.property, value);
        if let Some(easing) = &track.keyframe_easing {
            set_text(&keyframe, EASING, easing);
        }
        keyframes.push(&keyframe);
    }
    keyframes
}

fn cancel_all(animations: &[JsValue]) {
    for animation in animations {
        let Some(cancel) = method_of(animation, CANCEL) else {
            continue;
        };
        let _ = cancel.call0(animation);
    }
}
