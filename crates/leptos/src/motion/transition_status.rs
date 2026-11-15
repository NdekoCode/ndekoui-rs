//! Base UI's transition status for Leptos: an element that a condition
//! shows, which enters with `data-starting-style` and leaves with
//! `data-ending-style`, so its CSS transitions play, as Base UI's
//! `useTransitionStatus` and `useOpenChangeComplete` give them to a checkbox
//! indicator, a field error or a popup.
//!
//! ```ignore
//! let transition = use_transition_status(is_checked);
//! view! {
//!     <Show when=move || transition.is_mounted()>
//!         <span
//!             node_ref=transition.node()
//!             data-starting-style=move || transition.starting_style()
//!             data-ending-style=move || transition.ending_style()
//!         ></span>
//!     </Show>
//! }
//! ```
//!
//! An element shown when the part is created draws at rest. Shown later, it
//! draws its starting look for the frame it first appears in, then drops it
//! in a task posted after that frame, as React renders Base UI's next state.
//! Hidden, it takes its ending look and leaves the page once its finite
//! animations have finished.

use js_sys::{Array, Reflect};
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsValue;
use ndekoui_core::transition_status::{TransitionState, TransitionStatus};
use wasm_bindgen_futures::JsFuture;
use web_sys::Element;

use super::slide::method_of;
use super::timeline::{all_ended, post_task};

const GET_ANIMATIONS: &str = "getAnimations";
const EFFECT: &str = "effect";
const GET_TIMING: &str = "getTiming";
const DURATION: &str = "duration";
const ITERATIONS: &str = "iterations";
const PENDING: &str = "pending";
const PLAY_STATE: &str = "playState";
const FINISHED: &str = "finished";

/// The element a transition status follows, whatever its tag: give it to
/// the element's `node_ref`.
#[derive(Clone, Copy)]
pub struct TransitionPresenceNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for TransitionPresenceNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// The entry and exit of one element that a condition shows.
#[derive(Clone, Copy)]
pub struct TransitionPresence {
    state: RwSignal<TransitionState>,
    node: TransitionPresenceNode,
    /// Counts the changes, so a wait a later change has replaced does
    /// nothing once it ends.
    run: StoredValue<u64>,
}

impl TransitionPresence {
    /// Whether the element is in the page: while it is shown, and while it
    /// leaves. Draw the element under a `Show` that reads it.
    pub fn is_mounted(&self) -> bool {
        let state = self.state.get();
        state.is_mounted()
    }

    /// The step of its entry or exit, if one is under way.
    pub fn status(&self) -> Option<TransitionStatus> {
        let state = self.state.get();
        state.status()
    }

    /// The value of the element's `data-starting-style`.
    pub fn starting_style(&self) -> Option<&'static str> {
        let state = self.state.get();
        state.starting_style()
    }

    /// The value of the element's `data-ending-style`.
    pub fn ending_style(&self) -> Option<&'static str> {
        let state = self.state.get();
        state.ending_style()
    }

    /// The element's node: write `node_ref=transition.node()` on it.
    pub fn node(&self) -> TransitionPresenceNode {
        self.node
    }

    /// Moves the state when the element is shown or hidden, then waits for
    /// what ends the step it starts.
    fn follow(self, is_open: bool) {
        let current = self.state.get_untracked();
        let next = current.toggled(is_open);
        let has_changed = next != current;
        if has_changed {
            self.state.set(next);
        }
        let number = self.next_run();
        let waits_for_frame = next.waits_for_frame(is_open);
        if waits_for_frame {
            request_animation_frame(move || self.after_frame(number, is_open));
            return;
        }
        let waits_for_animations = next.waits_for_animations(is_open);
        if waits_for_animations {
            request_animation_frame(move || self.wait_for_animations(number, is_open));
        }
    }

    fn next_run(self) -> u64 {
        let number = self.run.get_value() + 1;
        self.run.set_value(number);
        number
    }

    fn is_running(self, number: u64) -> bool {
        let current = self.run.try_get_value();
        current == Some(number)
    }

    /// Drops the starting or ending look in a task posted after the frame,
    /// as React renders Base UI's next state once the frame is drawn.
    fn after_frame(self, number: u64, is_open: bool) {
        post_task(move || self.draw_frame(number, is_open));
    }

    fn draw_frame(self, number: u64, is_open: bool) {
        if !self.is_running(number) {
            return;
        }
        let current = self.state.get_untracked();
        let next = current.frame_drawn(is_open);
        self.state.set(next);
    }

    /// Waits for the element's finite animations, then lets it leave. An
    /// animation cancelled because the style changed again may have been
    /// replaced, so the wait starts over while one still runs.
    fn wait_for_animations(self, number: u64, is_open: bool) {
        if !self.is_running(number) {
            return;
        }
        let element = self.node.element.get_untracked();
        let Some(element) = element else {
            self.finish(number, is_open);
            return;
        };
        let animations = finite_animations(&element);
        let ended = all_ended(&animations);
        spawn_local(async move {
            let _ = JsFuture::from(ended).await;
            if !self.is_running(number) {
                return;
            }
            let replaced = finite_animations(&element);
            let still_runs = replaced.iter().any(is_unfinished);
            if still_runs {
                self.wait_for_animations(number, is_open);
                return;
            }
            self.finish(number, is_open);
        });
    }

    fn finish(self, number: u64, is_open: bool) {
        if !self.is_running(number) {
            return;
        }
        let current = self.state.get_untracked();
        let next = current.animations_finished(is_open);
        self.state.set(next);
    }
}

/// Follows an element that `is_open` shows: it draws at rest when shown
/// from the start, enters with its starting look when shown later, and
/// leaves with its ending look once hidden.
pub fn use_transition_status(is_open: impl Into<Signal<bool>>) -> TransitionPresence {
    let is_open = is_open.into();
    let starts_open = is_open.get_untracked();
    let starting_state = TransitionState::new(starts_open);
    let state = RwSignal::new(starting_state);
    let element = RwSignal::new_local(None);
    let node = TransitionPresenceNode { element };
    let run = StoredValue::new(0);
    let transition = TransitionPresence { state, node, run };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let open = is_open.get();
        transition.follow(open);
    });
    transition
}

/// The element's animations that end, as Base UI's `getFiniteAnimations`
/// lists them.
fn finite_animations(element: &Element) -> Vec<JsValue> {
    let mut finite = Vec::new();
    let Some(method) = method_of(element, GET_ANIMATIONS) else {
        return finite;
    };
    let Ok(found) = method.call0(element) else {
        return finite;
    };
    let animations = Array::from(&found);
    for animation in animations.iter() {
        let ends = is_finite(&animation);
        if ends {
            finite.push(animation);
        }
    }
    finite
}

fn is_finite(animation: &JsValue) -> bool {
    let effect_key = JsValue::from_str(EFFECT);
    let found = Reflect::get(animation, &effect_key);
    let Ok(effect) = found else {
        return false;
    };
    let Some(method) = method_of(&effect, GET_TIMING) else {
        return false;
    };
    let Ok(timing) = method.call0(&effect) else {
        return false;
    };
    let duration = number_of(&timing, DURATION);
    let iterations = number_of(&timing, ITERATIONS);
    let has_endless_duration = duration == Some(f64::INFINITY);
    let has_endless_iterations = iterations == Some(f64::INFINITY);
    !has_endless_duration && !has_endless_iterations
}

fn number_of(object: &JsValue, name: &str) -> Option<f64> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    let value = found.ok()?;
    value.as_f64()
}

fn bool_of(object: &JsValue, name: &str) -> Option<bool> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    let value = found.ok()?;
    value.as_bool()
}

fn string_of(object: &JsValue, name: &str) -> Option<String> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    let value = found.ok()?;
    value.as_string()
}

/// Whether the animation is waiting to start or has not finished.
fn is_unfinished(animation: &JsValue) -> bool {
    let pending = bool_of(animation, PENDING);
    let is_pending = pending == Some(true);
    let play_state = string_of(animation, PLAY_STATE);
    let has_finished = play_state.as_deref() == Some(FINISHED);
    is_pending || !has_finished
}
