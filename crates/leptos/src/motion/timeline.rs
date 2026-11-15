//! Dates an element's CSS transitions from the change that asked for them.
//! The browser starts a transition when it next draws the page, one or two
//! frames after the style changed, while motion dates its animations from
//! the moment they are asked for, so the first frame drawn shows them under
//! way. Setting each transition's `startTime` to that moment does the same,
//! and waiting for the transitions to finish keeps a leaving element in the
//! page until its move has played.

use js_sys::{Array, Function, Promise, Reflect};
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, MessageChannel};

use super::slide::method_of;

const GET_ANIMATIONS: &str = "getAnimations";
const TRANSITION_PROPERTY: &str = "transitionProperty";
const START_TIME: &str = "startTime";
const FINISHED: &str = "finished";
const PERFORMANCE: &str = "performance";
const NOW: &str = "now";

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
