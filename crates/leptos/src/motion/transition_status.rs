//! Base UI's transition status for Leptos: an element that a condition
//! shows, which enters with `data-starting-style` and leaves with
//! `data-ending-style`, so its CSS transitions play, as Base UI's
//! `useTransitionStatus` and `useOpenChangeComplete` give them to a checkbox
//! indicator, a field error, a collapsible panel or a popup.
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
//! `use_transition_status` takes the element out of the page once its exit
//! animations have finished. A part that decides this itself, such as a
//! collapsible panel or a popup, calls `use_transition_status_with` with Base
//! UI's options, learns when an entry or an exit is over from
//! `use_open_change_complete`, and takes the element out with `set_mounted`.
//!
//! An element shown when the part is created draws at rest, unless the part
//! asks for its entry. Shown later, it draws its starting look for the frame
//! it first appears in and drops it in a task posted after the next frame,
//! as React renders the state Base UI sets in `requestAnimationFrame`. A
//! discrete state change before that task, such as a field taking focus in
//! that frame, drops it at once, as React renders the pending state with
//! it. Hidden, it takes its ending look, at once or a frame late.

use std::cell::RefCell;

use js_sys::{Array, Promise, Reflect};
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::transition_status::{TransitionOptions, TransitionState, TransitionStatus};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Element, MutationObserver, MutationObserverInit};

use super::slide::method_of;
use super::timeline::post_task;

const STARTING_STYLE: &str = "data-starting-style";
const GET_ANIMATIONS: &str = "getAnimations";
const EFFECT: &str = "effect";
const GET_TIMING: &str = "getTiming";
const DURATION: &str = "duration";
const ITERATIONS: &str = "iterations";
const PENDING: &str = "pending";
const PLAY_STATE: &str = "playState";
const FINISHED: &str = "finished";

/// What a part runs once an entry or an exit is over.
type Completion = StoredValue<Box<dyn Fn()>, LocalStorage>;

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
    is_open: Signal<bool>,
    node: TransitionPresenceNode,
    /// Counts the frame waits, so one a later change has replaced does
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

    /// The step of its entry or exit, if one is under way, or `Idle` at rest
    /// for a part that asks for that step.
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

    /// Puts the element in the page or takes it out, as Base UI's
    /// `setMounted`: a part made with `use_transition_status_with` takes it
    /// out once its exit is over. Taken out while shown, it comes back with
    /// its starting look; put in as it shows, it draws at rest.
    pub fn set_mounted(&self, mounted: bool) {
        let Some(is_open) = self.is_open.try_get_untracked() else {
            return;
        };
        let Some(current) = self.state.try_get_untracked() else {
            return;
        };
        let next = current.mounted_set(is_open, mounted);
        let has_changed = next != current;
        if has_changed {
            self.settle(next, is_open);
        }
    }

    /// Moves the state when the element is shown or hidden, then waits for
    /// the frame that moves its step on.
    fn follow(self, is_open: bool) {
        let current = self.state.get_untracked();
        let next = current.toggled(is_open);
        self.settle(next, is_open);
    }

    /// Takes a hidden element out of the page once its exit is over.
    fn finish_exit(self) {
        let Some(is_open) = self.is_open.try_get_untracked() else {
            return;
        };
        let Some(current) = self.state.try_get_untracked() else {
            return;
        };
        let next = current.animations_finished(is_open);
        let has_changed = next != current;
        if has_changed {
            self.settle(next, is_open);
        }
    }

    /// Takes the next state, then waits for the frame that moves its step
    /// on, in place of any earlier wait.
    fn settle(self, next: TransitionState, is_open: bool) {
        let current = self.state.get_untracked();
        let has_changed = next != current;
        if has_changed {
            self.state.set(next);
        }
        let number = next_run(self.run);
        let waits_for_frame = next.waits_for_frame(is_open);
        if waits_for_frame {
            request_animation_frame(move || self.after_frame(number, is_open));
        }
    }

    /// Moves the step on once the frame callback has run, as React renders
    /// the state Base UI sets in `requestAnimationFrame`: the step, an entry
    /// or a deferred ending, waits for a task posted after that frame, or for
    /// a discrete state change before it.
    fn after_frame(self, number: u64, is_open: bool) {
        defer_step(move || self.draw_frame(number, is_open));
    }

    fn draw_frame(self, number: u64, is_open: bool) {
        let is_running = is_run(self.run, number);
        if !is_running {
            return;
        }
        let current = self.state.get_untracked();
        let next = current.frame_drawn(is_open);
        self.settle(next, is_open);
    }
}

/// Follows an element that `is_open` shows, and takes it out of the page
/// once its exit animations have finished: it draws at rest when shown from
/// the start, enters with its starting look when shown later, and leaves
/// with its ending look once hidden.
pub fn use_transition_status(is_open: impl Into<Signal<bool>>) -> TransitionPresence {
    let is_open = is_open.into();
    let options = TransitionOptions::default();
    let transition = use_transition_status_with(is_open, options);
    let is_hidden = Signal::derive(move || !is_open.get());
    use_open_change_complete(transition, is_open, is_hidden, move || {
        transition.finish_exit();
    });
    transition
}

/// Follows an element as `use_transition_status` does, and runs
/// `on_complete` with whether it is open once the animations a change of
/// `is_open` starts have finished, as Base UI's `onOpenChangeComplete`.
pub fn use_transition_status_then(
    is_open: impl Into<Signal<bool>>,
    on_complete: Callback<bool>,
) -> TransitionPresence {
    let is_open = is_open.into();
    let options = TransitionOptions::default();
    let transition = use_transition_status_with(is_open, options);
    use_open_change_complete(transition, is_open, Signal::stored(true), move || {
        let open = is_open.get_untracked();
        if !open {
            transition.finish_exit();
        }
        on_complete.run(open);
    });
    transition
}

/// Follows an element that `is_open` shows, walked with Base UI's
/// `options`, which the part reads once. The element stays in the page
/// until the part takes it out with `set_mounted`, as Base UI's
/// `useTransitionStatus` leaves it.
pub fn use_transition_status_with(
    is_open: impl Into<Signal<bool>>,
    options: TransitionOptions,
) -> TransitionPresence {
    let is_open = is_open.into();
    let starts_open = is_open.get_untracked();
    let starting_state = TransitionState::with_options(starts_open, options);
    let state = RwSignal::new(starting_state);
    let element = RwSignal::new_local(None);
    let node = TransitionPresenceNode { element };
    let run = StoredValue::new(0);
    let transition = TransitionPresence {
        state,
        is_open,
        node,
        run,
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let open = is_open.get();
        transition.follow(open);
    });
    transition
}

/// Runs `on_complete` once the element of `transition` has finished the
/// animations a change of `is_open` starts, while `enabled`, as Base UI's
/// `useOpenChangeComplete`: a frame after the change, or, for an element
/// shown with its starting look, once that look has gone. An element out of
/// the page runs nothing, and a later change, or the end of the part, drops
/// the wait.
pub fn use_open_change_complete(
    transition: TransitionPresence,
    is_open: impl Into<Signal<bool>>,
    enabled: impl Into<Signal<bool>>,
    on_complete: impl Fn() + 'static,
) {
    let is_open = is_open.into();
    let enabled = enabled.into();
    let boxed: Box<dyn Fn()> = Box::new(on_complete);
    let completion = StoredValue::new_local(boxed);
    let watch = CompletionWatch::new();
    // Effects run after mount, and never on the server. A new element, such
    // as one shown again after it left, starts the wait over.
    Effect::new(move |_| {
        let open = is_open.get();
        let is_enabled = enabled.get();
        let element = transition.node.element.get();
        let number = watch.restart();
        if !is_enabled {
            return;
        }
        let Some(element) = element else {
            return;
        };
        request_animation_frame(move || watch.begin(number, element, open, completion));
    });
    on_cleanup(move || {
        let _ = watch.restart();
    });
}

/// The wait for the end of an entry or an exit.
#[derive(Clone, Copy)]
struct CompletionWatch {
    /// Counts the waits, so one a later change has replaced does nothing
    /// once it ends.
    run: StoredValue<u64>,
    /// What waits for the starting look to go.
    observer: StoredValue<Option<StartingStyleObserver>, LocalStorage>,
}

/// A mutation observer that waits for the starting look to go, with the
/// callback it runs. Dropping it stops the observer.
struct StartingStyleObserver {
    observer: MutationObserver,
    _callback: Closure<dyn FnMut(JsValue, MutationObserver)>,
}

impl Drop for StartingStyleObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

impl CompletionWatch {
    fn new() -> Self {
        let run = StoredValue::new(0);
        let observer = StoredValue::new_local(None);
        Self { run, observer }
    }

    /// Drops the wait under way and numbers the next one.
    fn restart(self) -> u64 {
        let taken = self.observer.try_update_value(Option::take);
        drop(taken);
        next_run(self.run)
    }

    /// Starts the wait a frame after the change: an element out of the page
    /// runs nothing, and one shown with its starting look waits for that look
    /// to go first.
    fn begin(self, number: u64, element: Element, is_open: bool, completion: Completion) {
        let is_running = is_run(self.run, number);
        if !is_running {
            return;
        }
        let is_in_page = element.is_connected();
        if !is_in_page {
            return;
        }
        let has_starting_style = element.has_attribute(STARTING_STYLE);
        let waits_for_starting_style = is_open && has_starting_style;
        if waits_for_starting_style {
            self.observe_starting_style(number, element, completion);
            return;
        }
        self.wait_for_animations(number, element, completion);
    }

    fn observe_starting_style(self, number: u64, element: Element, completion: Completion) {
        let watched = element.clone();
        let on_mutation = move |_: JsValue, observer: MutationObserver| {
            let still_starts = watched.has_attribute(STARTING_STYLE);
            if still_starts {
                return;
            }
            observer.disconnect();
            let target = watched.clone();
            self.wait_for_animations(number, target, completion);
        };
        let callback = Closure::<dyn FnMut(JsValue, MutationObserver)>::new(on_mutation);
        let function = callback.as_ref().unchecked_ref();
        let Ok(observer) = MutationObserver::new(function) else {
            return;
        };
        let options = MutationObserverInit::new();
        options.set_attributes(true);
        let watched_name = JsValue::from_str(STARTING_STYLE);
        let filter = Array::of1(&watched_name);
        options.set_attribute_filter(&filter);
        let observed = observer.observe_with_options(&element, &options);
        if observed.is_err() {
            return;
        }
        let kept = StartingStyleObserver {
            observer,
            _callback: callback,
        };
        let _ = self.observer.try_set_value(Some(kept));
    }

    /// Waits for the element's finite animations, as Base UI's
    /// `useAnimationsFinished` does: one cancelled because the style changed
    /// again may have been replaced, so the wait starts over while one still
    /// runs.
    fn wait_for_animations(self, number: u64, element: Element, completion: Completion) {
        let is_running = is_run(self.run, number);
        if !is_running {
            return;
        }
        let can_list = method_of(&element, GET_ANIMATIONS).is_some();
        if !can_list {
            complete(completion);
            return;
        }
        let animations = finite_animations(&element);
        let finished = all_finished(&animations);
        spawn_local(async move {
            let settled = JsFuture::from(finished).await;
            let is_running = is_run(self.run, number);
            if !is_running {
                return;
            }
            let was_cancelled = settled.is_err();
            if was_cancelled {
                let current = finite_animations(&element);
                let still_runs = current.iter().any(is_unfinished);
                if still_runs {
                    self.wait_for_animations(number, element, completion);
                    return;
                }
            }
            complete(completion);
        });
    }
}

thread_local! {
    /// The steps waiting for their task, in the order their frames ran.
    static DEFERRED_STEPS: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };
}

/// Runs `step` in a task posted after the frame, as React renders a state
/// set outside an event, unless `render_deferred_steps` runs it first.
fn defer_step(step: impl FnOnce() + 'static) {
    let boxed: Box<dyn FnOnce()> = Box::new(step);
    let waiting = DEFERRED_STEPS.with_borrow_mut(|steps| {
        steps.push(boxed);
        steps.len()
    });
    let is_first = waiting == 1;
    if is_first {
        post_task(render_deferred_steps);
    }
}

/// Moves on at once every step waiting for its task, as React renders
/// the pending state together with a discrete update: call it when a focus
/// or another discrete event changes a part's state, as Base UI's field
/// `setFocused` does.
pub(crate) fn render_deferred_steps() {
    let steps = DEFERRED_STEPS.with_borrow_mut(std::mem::take);
    for step in steps {
        step();
    }
}

fn next_run(run: StoredValue<u64>) -> u64 {
    let current = run.try_get_value();
    let last = current.unwrap_or_default();
    let number = last + 1;
    let _ = run.try_set_value(number);
    number
}

fn is_run(run: StoredValue<u64>, number: u64) -> bool {
    let current = run.try_get_value();
    current == Some(number)
}

fn complete(completion: Completion) {
    completion.try_with_value(|on_complete| on_complete());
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

/// Whether the animation ends: one without timing counts as ending, as in
/// Base UI.
fn is_finite(animation: &JsValue) -> bool {
    let Some(timing) = timing_of(animation) else {
        return true;
    };
    let duration = number_of(&timing, DURATION);
    let iterations = number_of(&timing, ITERATIONS);
    let has_endless_duration = duration == Some(f64::INFINITY);
    let has_endless_iterations = iterations == Some(f64::INFINITY);
    !has_endless_duration && !has_endless_iterations
}

fn timing_of(animation: &JsValue) -> Option<JsValue> {
    let effect_key = JsValue::from_str(EFFECT);
    let found = Reflect::get(animation, &effect_key);
    let effect = found.ok()?;
    let method = method_of(&effect, GET_TIMING)?;
    let timing = method.call0(&effect);
    timing.ok()
}

/// Settles once every animation has finished, and fails as soon as one is
/// cancelled, as `Promise.all` over their `finished` promises does.
fn all_finished(animations: &[JsValue]) -> Promise {
    let key = JsValue::from_str(FINISHED);
    let promises = Array::new();
    for animation in animations {
        let found = Reflect::get(animation, &key);
        let finished = found.unwrap_or(JsValue::UNDEFINED);
        promises.push(&finished);
    }
    Promise::all(&promises)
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
