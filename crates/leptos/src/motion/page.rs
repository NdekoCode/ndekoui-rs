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

const PASSIVE: Phase = Phase {
    capture: false,
    passive: true,
};

type EntriesCallback = Closure<dyn FnMut(Array)>;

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

struct SizeObserver {
    observer: ResizeObserver,
    _on_resize: EntriesCallback,
}

impl Drop for SizeObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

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

struct ScreenObserver {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl Drop for ScreenObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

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

#[derive(Clone, Debug, PartialEq)]
pub struct PlayTiming {
    pub duration_ms: f64,
    pub rounds: f64,
    pub easing: String,
    pub alternates: bool,
    pub holds: bool,
}

pub struct PlayedKeyframes {
    animation: JsValue,
    on_finish: Option<Closure<dyn FnMut()>>,
}

impl PlayedKeyframes {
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
