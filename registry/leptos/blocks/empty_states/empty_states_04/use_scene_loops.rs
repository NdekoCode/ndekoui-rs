//! Calm loops on opacity and transform only, as Web Animations made once
//! and paused whenever the scene is not on screen. Under reduced motion
//! none is made, so the scene stays as drawn.

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Array, Function, JSON, Object, Reflect};
use ndekoui_leptos::use_prefers_reduced_motion;

const PLAY: &str = "play";

const PAUSE: &str = "pause";

const CANCEL: &str = "cancel";

const EASING: &str = "ease-in-out";

/// One loop of a scene: the parts `selector` finds, the keyframes they
/// play and their timing.
pub struct SceneLoop {
    pub selector: &'static str,
    /// The keyframes, as the JSON array `element.animate` takes.
    pub keyframes: &'static str,
    pub duration: f64,
    /// Each part after the first starts this much later, so the loop
    /// travels across them.
    pub stagger: f64,
}

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

fn call(object: &JsValue, name: &str) {
    let Some(method) = method_of(object, name) else {
        return;
    };
    let _ = method.call0(object);
}

fn set_option(options: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(options, &key, value);
}

/// The timing of the part at `index`: endless, eased both ways, and
/// started `index` staggers late.
fn options_of(scene_loop: &SceneLoop, index: u32) -> Object {
    let options = Object::new();
    let duration = JsValue::from_f64(scene_loop.duration);
    set_option(&options, "duration", &duration);
    let delay_ms = f64::from(index) * scene_loop.stagger;
    let delay = JsValue::from_f64(delay_ms);
    set_option(&options, "delay", &delay);
    let iterations = JsValue::from_f64(f64::INFINITY);
    set_option(&options, "iterations", &iterations);
    let easing = JsValue::from_str(EASING);
    set_option(&options, "easing", &easing);
    options
}

/// The parts under `root` that `selector` finds.
fn parts_of(root: &Element, selector: &str) -> Array {
    let Some(query) = method_of(root, "querySelectorAll") else {
        return Array::new();
    };
    let selector = JsValue::from_str(selector);
    let Ok(found) = query.call1(root, &selector) else {
        return Array::new();
    };
    Array::from(&found)
}

/// `part.animate(keyframes, options)`, or `None` when the page refuses it.
fn animate(part: &JsValue, keyframes: &JsValue, options: &Object) -> Option<JsValue> {
    let method = method_of(part, "animate")?;
    method.call2(part, keyframes, options).ok()
}

/// Makes every loop of the scene, paused.
fn start_loops(root: &Element, loops: &[SceneLoop]) -> Vec<JsValue> {
    let mut created = Vec::new();
    for scene_loop in loops {
        let Ok(keyframes) = JSON::parse(scene_loop.keyframes) else {
            continue;
        };
        let parts = parts_of(root, scene_loop.selector);
        for (index, part) in (0_u32..).zip(parts.iter()) {
            let options = options_of(scene_loop, index);
            let Some(animation) = animate(&part, &keyframes, &options) else {
                continue;
            };
            call(&animation, PAUSE);
            created.push(animation);
        }
    }
    created
}

fn method_name_of(is_playing: bool) -> &'static str {
    if is_playing {
        return PLAY;
    }
    PAUSE
}

fn play_or_pause(animations: &[JsValue], is_playing: bool) {
    let name = method_name_of(is_playing);
    for animation in animations {
        call(animation, name);
    }
}

fn cancel_all(animations: &[JsValue]) {
    for animation in animations {
        call(animation, CANCEL);
    }
}

/// `useSceneLoops`: the loops of the scene `root` holds, made once it is in
/// the page and played only while `is_playing`.
pub fn use_scene_loops(root: NodeRef<Div>, loops: &'static [SceneLoop], is_playing: Signal<bool>) {
    let should_reduce_motion = use_prefers_reduced_motion();
    let running = StoredValue::new_local(Vec::<JsValue>::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let element = root.get();
        let is_still = should_reduce_motion.get();
        let stopped = running.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        cancel_all(&stopped);
        if is_still {
            return;
        }
        let Some(element) = element else {
            return;
        };
        let created = start_loops(&element, loops);
        let playing = is_playing.get_untracked();
        play_or_pause(&created, playing);
        running.set_value(created);
    });
    Effect::new(move |_| {
        let playing = is_playing.get();
        running.with_value(|animations| play_or_pause(animations, playing));
    });
    on_cleanup(move || {
        let stopped = running.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        cancel_all(&stopped);
    });
}
