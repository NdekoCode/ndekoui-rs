//! What the pointer-following and light-drawing items ask of the page: a
//! listener on any element, an observer of sizes, an observer of what is
//! on screen, keyframes played with the Web Animations API, and typed
//! custom properties.
//!
//! ```ignore
//! Effect::new(move |_| {
//!     let Some(card) = card.get() else {
//!         return;
//!     };
//!     listen(&card, "mouseleave", move |_: MouseEvent| dim());
//! });
//! ```
//!
//! A listener or an observer belongs to the effect that starts it: it stops
//! when the effect runs again or goes away.

use js_sys::{Array, JSON, Object, Reflect};
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Element, Event, EventTarget, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, ResizeObserver,
};

use super::slide::method_of;
use super::travel::{set_number, set_text};
use crate::listener::{Listener, Phase};

/// As the event bubbles, without the right to cancel it.
const PASSIVE: Phase = Phase {
    capture: false,
    passive: true,
};

type EntriesCallback = Closure<dyn FnMut(Array)>;

/// Runs `handler` for each `kind` event of `target`, read as an `E`.
pub fn listen<E: JsCast>(
    target: &EventTarget,
    kind: &'static str,
    mut handler: impl FnMut(E) + 'static,
) {
    let listener = Listener::new(target, kind, PASSIVE, move |event: Event| {
        let event: E = event.unchecked_into();
        handler(event);
    });
    StoredValue::new_local(listener);
}

/// A resize observer, which stops when it is dropped.
struct SizeObserver {
    observer: ResizeObserver,
    _on_resize: EntriesCallback,
}

impl Drop for SizeObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Runs `on_change` once `elements` are laid out, then each time one of
/// them changes its size.
pub fn observe_size(elements: &[&Element], mut on_change: impl FnMut() + 'static) {
    let on_resize = EntriesCallback::new(move |_: Array| on_change());
    let callback = on_resize.as_ref().unchecked_ref();
    let Ok(observer) = ResizeObserver::new(callback) else {
        return;
    };
    for element in elements {
        observer.observe(element);
    }
    StoredValue::new_local(SizeObserver {
        observer,
        _on_resize: on_resize,
    });
}

/// An intersection observer, which stops when it is dropped.
struct ScreenObserver {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl Drop for ScreenObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Runs `on_change` with whether `element` is on screen, or within
/// `margin` pixels of it, at first and each time that changes.
pub fn observe_screen(element: &Element, margin: f64, mut on_change: impl FnMut(bool) + 'static) {
    let on_entries = EntriesCallback::new(move |entries: Array| {
        let last = entries.iter().last();
        let Some(last) = last else {
            return;
        };
        let entry: IntersectionObserverEntry = last.unchecked_into();
        on_change(entry.is_intersecting());
    });
    let options = IntersectionObserverInit::new();
    let root_margin = format!("{margin}px");
    options.set_root_margin(&root_margin);
    let callback = on_entries.as_ref().unchecked_ref();
    let Ok(observer) = IntersectionObserver::new_with_options(callback, &options) else {
        return;
    };
    observer.observe(element);
    StoredValue::new_local(ScreenObserver {
        observer,
        _on_entries: on_entries,
    });
}

/// How keyframes play, as `element.animate` takes it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayTiming {
    /// One round, in milliseconds.
    pub duration_ms: f64,
    /// How many rounds: `f64::INFINITY` never ends.
    pub rounds: f64,
    /// The easing of a round, as CSS writes it.
    pub easing: String,
    /// Whether every other round plays backwards, as motion's `mirror`.
    pub alternates: bool,
    /// Whether the last keyframe stays once the rounds are over.
    pub holds: bool,
}

/// Keyframes an element plays. Dropping it cancels them.
pub struct PlayedKeyframes {
    animation: JsValue,
    on_finish: Option<Closure<dyn FnMut()>>,
}

impl PlayedKeyframes {
    /// Plays `keyframes`, a JSON array, on `element`. It is `None` when
    /// the page refuses them.
    pub fn start(element: &Element, keyframes: &str, timing: &PlayTiming) -> Option<Self> {
        let keyframes = JSON::parse(keyframes).ok()?;
        let options = Object::new();
        set_number(&options, "duration", timing.duration_ms);
        set_number(&options, "iterations", timing.rounds);
        set_text(&options, "easing", &timing.easing);
        if timing.alternates {
            set_text(&options, "direction", "alternate");
        }
        if timing.holds {
            set_text(&options, "fill", "both");
        }
        let animate = method_of(element, "animate")?;
        let animation = animate.call2(element, &keyframes, &options).ok()?;
        Some(Self {
            animation,
            on_finish: None,
        })
    }

    /// Runs `handler` when the rounds are over. A cancelled animation never
    /// runs it.
    pub fn on_finish(&mut self, handler: impl FnMut() + 'static) {
        let callback = Closure::<dyn FnMut()>::new(handler);
        self.set("onfinish", callback.as_ref());
        self.on_finish = Some(callback);
    }

    pub fn is_running(&self) -> bool {
        let state = self.get("playState");
        let state = state.as_string();
        state.as_deref() == Some("running")
    }

    pub fn play(&self) {
        self.call("play");
    }

    pub fn pause(&self) {
        self.call("pause");
    }

    /// Where the animation is, in milliseconds from its start.
    pub fn time(&self) -> f64 {
        let time = self.get("currentTime");
        time.as_f64().unwrap_or_default()
    }

    pub fn set_time(&self, time: f64) {
        let time = JsValue::from_f64(time);
        self.set("currentTime", &time);
    }

    fn get(&self, name: &str) -> JsValue {
        let key = JsValue::from_str(name);
        let found = Reflect::get(&self.animation, &key);
        found.unwrap_or(JsValue::UNDEFINED)
    }

    fn set(&self, name: &str, value: &JsValue) {
        let key = JsValue::from_str(name);
        let _ = Reflect::set(&self.animation, &key, value);
    }

    fn call(&self, name: &str) {
        let Some(method) = method_of(&self.animation, name) else {
            return;
        };
        let _ = method.call0(&self.animation);
    }
}

impl Drop for PlayedKeyframes {
    fn drop(&mut self) {
        if self.on_finish.is_some() {
            self.set("onfinish", &JsValue::NULL);
        }
        self.call("cancel");
    }
}

/// Gives a custom property a type, such as `<color>`, so transitions and
/// keyframes can move it. A property the page already knows stays as it is.
pub fn register_property(name: &str, syntax: &str, inherits: bool, initial_value: &str) {
    let window = window();
    let key = JsValue::from_str("CSS");
    let Ok(css) = Reflect::get(&window, &key) else {
        return;
    };
    let Some(register) = method_of(&css, "registerProperty") else {
        return;
    };
    let definition = Object::new();
    set_text(&definition, "name", name);
    set_text(&definition, "syntax", syntax);
    set_text(&definition, "initialValue", initial_value);
    let inherits_key = JsValue::from_str("inherits");
    let inherits = JsValue::from_bool(inherits);
    let _ = Reflect::set(&definition, &inherits_key, &inherits);
    let _ = register.call1(&css, &definition);
}
