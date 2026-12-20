use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys;
use leptos::web_sys::js_sys::{Array, Function, JSON, Object, Reflect};

use super::showing::use_showing;

const PLAY: &str = "play";
const PAUSE: &str = "pause";
const CANCEL: &str = "cancel";
const FINISH: &str = "finish";

/// Endless animations that run only while their host shows. Off screen
/// and in a hidden tab they are paused: they keep their place and ask for
/// no frame. They go away with the host.
#[derive(Clone, Copy)]
pub struct Loops {
    running: StoredValue<Vec<JsValue>, LocalStorage>,
    is_showing: Signal<bool>,
}

impl Loops {
    /// Cancels the animations the host ran, and runs `started` in their
    /// place, paused until the host shows.
    pub fn replace(&self, started: Vec<JsValue>) {
        let is_showing = self.is_showing.get_untracked();
        hold_or_play(&started, is_showing);
        let stopped = self
            .running
            .try_update_value(|running| std::mem::replace(running, started));
        let stopped = stopped.unwrap_or_default();
        call_each(&stopped, CANCEL);
    }

    /// Whether the host shows.
    pub fn is_showing(&self) -> Signal<bool> {
        self.is_showing
    }
}

/// The endless animations of the host `host` holds, as `runWhileShowing`.
pub fn use_loops<E>(host: NodeRef<E>) -> Loops
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let is_showing = use_showing(host);
    let running = StoredValue::new_local(Vec::<JsValue>::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let showing = is_showing.get();
        running.with_value(|running| hold_or_play(running, showing));
    });
    on_cleanup(move || {
        let stopped = running.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        call_each(&stopped, CANCEL);
    });
    Loops {
        running,
        is_showing,
    }
}

fn method_name_of(is_showing: bool) -> &'static str {
    if is_showing {
        return PLAY;
    }
    PAUSE
}

fn hold_or_play(animations: &[JsValue], is_showing: bool) {
    let name = method_name_of(is_showing);
    call_each(animations, name);
}

/// The method `name` of `object`, when it has one.
pub fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

fn call_each(objects: &[JsValue], name: &str) {
    for object in objects {
        let Some(method) = method_of(object, name) else {
            continue;
        };
        let _ = method.call0(object);
    }
}

fn set_value(object: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

/// `element.animate(keyframes, options)`, both written as JSON. `forever`
/// repeats it without end, as `iterations: Infinity`, which JSON cannot
/// write. It is `None` when the page refuses them.
pub fn animate(
    element: &Element,
    keyframes: &str,
    options: &str,
    forever: bool,
) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let options = JSON::parse(options).ok()?;
    let options: Object = options.dyn_into().ok()?;
    if forever {
        let iterations = JsValue::from_f64(f64::INFINITY);
        set_value(&options, "iterations", &iterations);
    }
    let animate = method_of(element, "animate")?;
    animate.call2(element, &keyframes, &options).ok()
}

/// The prototype of the page's CSS transitions.
fn transition_prototype() -> Option<Object> {
    let global = js_sys::global();
    let name = JsValue::from_str("CSSTransition");
    let constructor = Reflect::get(&global, &name).ok()?;
    let key = JsValue::from_str("prototype");
    let prototype = Reflect::get(&constructor, &key).ok()?;
    prototype.dyn_into::<Object>().ok()
}

/// Lands every transition still running under `host` at its end value. A
/// transition asks for frames until it ends, on screen or not, and a host
/// that stops showing must ask for none.
pub fn land_transitions(host: &Element) {
    let Some(get_animations) = method_of(host, "getAnimations") else {
        return;
    };
    let Some(transition) = transition_prototype() else {
        return;
    };
    let options = Object::new();
    let subtree = JsValue::from_bool(true);
    set_value(&options, "subtree", &subtree);
    let Ok(animations) = get_animations.call1(host, &options) else {
        return;
    };
    let animations = Array::from(&animations);
    for animation in animations.iter() {
        let is_transition = transition.is_prototype_of(&animation);
        if !is_transition {
            continue;
        }
        let Some(finish) = method_of(&animation, FINISH) else {
            continue;
        };
        let _ = finish.call0(&animation);
    }
}
