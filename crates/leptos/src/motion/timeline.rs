//! Dates an element's CSS transitions from the change that asked for them.
//! The browser starts a transition when it next draws the page, one or two
//! frames after the style changed, while motion dates its animations from
//! the moment they are asked for, so the first frame drawn shows them under
//! way. Setting each transition's `startTime` to that moment does the same,
//! and waiting for the transitions to finish keeps a leaving element in the
//! page until its move has played.
//!
//! Motion asks for its animations as soon as React has drawn the change,
//! which takes it a few milliseconds after a click, while Rust may take
//! longer to reach the part that moves. So a move is dated from the moment
//! its change began: the input event that started it, or the end of the
//! move it follows, until the page draws its next frame.

use std::cell::Cell;

use js_sys::{Array, Function, Promise, Reflect};
use leptos::prelude::request_animation_frame;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use web_sys::{AddEventListenerOptions, Element, MessageChannel};

use super::slide::method_of;

const GET_ANIMATIONS: &str = "getAnimations";
const TRANSITION_PROPERTY: &str = "transitionProperty";
const START_TIME: &str = "startTime";
const FINISHED: &str = "finished";
const PERFORMANCE: &str = "performance";
const NOW: &str = "now";

/// How far back a move may be dated, in milliseconds: a change the page
/// took longer to reach starts from the moment it is reached, as motion
/// starts an animation asked for more than 40ms before it could run.
const MAX_START_DELAY_MS: f64 = 40.0;

/// The input events that start a change.
const CHANGE_EVENTS: [&str; 11] = [
    "pointerdown",
    "pointerup",
    "pointerover",
    "pointerout",
    "click",
    "keydown",
    "keyup",
    "input",
    "change",
    "focusin",
    "focusout",
];

/// A change the page has not drawn yet.
#[derive(Clone, Copy)]
struct Change {
    /// Tells this change from a later one.
    number: u64,
    /// When it began, on the page's clock.
    began_at: f64,
}

thread_local! {
    /// The change the page draws next, if one began since its last frame.
    static CHANGE: Cell<Option<Change>> = const { Cell::new(None) };
    /// The number of the next change.
    static NEXT_CHANGE: Cell<u64> = const { Cell::new(0) };
    /// Whether the page tells this module of its input events.
    static IS_LISTENING: Cell<bool> = const { Cell::new(false) };
}

/// The time on the page's clock, in milliseconds: the clock the document
/// timeline counts in. `None` without a page.
pub(super) fn now() -> Option<f64> {
    let window = web_sys::window()?;
    let key = JsValue::from_str(PERFORMANCE);
    let found = Reflect::get(&window, &key);
    let performance = found.ok()?;
    let method = method_of(&performance, NOW)?;
    let time = method.call0(&performance);
    let time = time.ok()?;
    time.as_f64()
}

/// Notes that a change begins now: moves asked for before the page draws
/// its next frame are dated from this moment.
pub(super) fn mark_change() {
    let Some(began_at) = now() else {
        return;
    };
    let number = NEXT_CHANGE.get();
    NEXT_CHANGE.set(number + 1);
    let change = Change { number, began_at };
    CHANGE.set(Some(change));
    request_animation_frame(move || forget_change(number));
}

/// Forgets the change numbered `number` once the page draws a frame,
/// unless a later change took its place.
fn forget_change(number: u64) {
    let current = CHANGE.get();
    let Some(change) = current else {
        return;
    };
    let is_same = change.number == number;
    if is_same {
        CHANGE.set(None);
    }
}

/// The moment a move asked for now starts from: when its change began, or
/// now when no change is pending or it began more than 40ms ago.
pub(super) fn change_start() -> Option<f64> {
    let current = now()?;
    let Some(change) = CHANGE.get() else {
        return Some(current);
    };
    let delay = current - change.began_at;
    let is_too_late = delay > MAX_START_DELAY_MS;
    if is_too_late {
        return Some(current);
    }
    Some(change.began_at)
}

/// Marks a change at each input event of the page, once per page, so the
/// moves it asks for are dated from the event.
pub(super) fn listen_for_changes() {
    let is_listening = IS_LISTENING.get();
    if is_listening {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    IS_LISTENING.set(true);
    let listener = Closure::<dyn Fn()>::new(mark_change);
    let options = AddEventListenerOptions::new();
    options.set_capture(true);
    options.set_passive(true);
    let function: &Function = listener.as_ref().unchecked_ref();
    for name in CHANGE_EVENTS {
        let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
            name, function, &options,
        );
    }
    // The page keeps the listener for as long as it lives.
    listener.forget();
}

/// Dates the CSS transitions the element runs on `properties` from the
/// moment their change began, as motion dates its animations, so the first
/// frame the page draws shows them under way. Give the element the look
/// that starts them first. Gives how long ago the change began, in
/// milliseconds, so a wait for the end of the moves can be shortened by it.
/// The first call also starts marking the page's input events as changes.
pub fn date_from_change(element: &Element, properties: &[&str]) -> f64 {
    listen_for_changes();
    let Some(current) = now() else {
        return 0.0;
    };
    let Some(start) = change_start() else {
        return 0.0;
    };
    let _ = date_transitions(element, properties, start);
    current - start
}

/// The CSS transitions the element runs on `properties`. Listing them makes
/// the browser apply the element's style first, so the transitions its last
/// change asks for are among them.
pub(super) fn transitions_on(element: &Element, properties: &[&str]) -> Vec<JsValue> {
    let mut transitions = Vec::new();
    let Some(method) = method_of(element, GET_ANIMATIONS) else {
        return transitions;
    };
    let Ok(found) = method.call0(element) else {
        return transitions;
    };
    let animations = Array::from(&found);
    for animation in animations.iter() {
        let moves_one = moves_one_of(&animation, properties);
        if moves_one {
            transitions.push(animation);
        }
    }
    transitions
}

/// The CSS transitions the element runs on `properties`, each dated from
/// `start`.
pub(super) fn date_transitions(element: &Element, properties: &[&str], start: f64) -> Vec<JsValue> {
    let transitions = transitions_on(element, properties);
    let key = JsValue::from_str(START_TIME);
    let start_time = JsValue::from_f64(start);
    for transition in &transitions {
        let _ = Reflect::set(transition, &key, &start_time);
    }
    transitions
}

/// A promise kept once every animation has finished or been cancelled.
pub(super) fn all_ended(animations: &[JsValue]) -> Promise {
    let key = JsValue::from_str(FINISHED);
    let promises = Array::new();
    for animation in animations {
        let found = Reflect::get(animation, &key);
        let finished = found.unwrap_or(JsValue::UNDEFINED);
        promises.push(&finished);
    }
    Promise::all_settled(&promises)
}

/// Runs `callback` in a task posted through a message channel, as React
/// posts the render that drops a finished element: a move that ends while
/// the page draws a frame shows its last look in that frame. At once when
/// the page has no channel.
pub(super) fn post_task(callback: impl FnOnce() + 'static) {
    let Ok(channel) = MessageChannel::new() else {
        callback();
        return;
    };
    let handler = Closure::once_into_js(callback);
    let function: &Function = handler.unchecked_ref();
    let receiving = channel.port1();
    receiving.set_onmessage(Some(function));
    let sending = channel.port2();
    let posted = sending.post_message(&JsValue::NULL);
    let has_failed = posted.is_err();
    if has_failed {
        receiving.set_onmessage(None);
        let _ = function.call0(&JsValue::NULL);
    }
}

/// Whether the animation is a CSS transition of one of `properties`.
fn moves_one_of(animation: &JsValue, properties: &[&str]) -> bool {
    let key = JsValue::from_str(TRANSITION_PROPERTY);
    let found = Reflect::get(animation, &key);
    let Ok(property) = found else {
        return false;
    };
    let Some(property) = property.as_string() else {
        return false;
    };
    let name = property.as_str();
    properties.contains(&name)
}
