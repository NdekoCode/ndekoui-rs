use js_sys::{Array, Object};
use leptos::html::Div;
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit};

use super::reflect::{field_of, method_of, set_field};

const VIEW_MARGIN: &str = "100px 0px";

pub struct ViewWatch {
    observer: IntersectionObserver,
    _on_entries: Closure<dyn FnMut(Array)>,
}

impl ViewWatch {
    pub fn new(
        element: &Element,
        margin: &str,
        on_change: impl FnMut(bool) + 'static,
    ) -> Option<Self> {
        let mut on_change = on_change;
        let read_entries = move |entries: Array| {
            let Some(is_in_view) = latest_intersection_of(&entries) else {
                return;
            };
            on_change(is_in_view);
        };
        let on_entries = Closure::<dyn FnMut(Array)>::new(read_entries);
        let callback = on_entries.as_ref().unchecked_ref();
        let options = IntersectionObserverInit::new();
        options.set_root_margin(margin);
        let observer = IntersectionObserver::new_with_options(callback, &options).ok()?;
        observer.observe(element);
        Some(Self {
            observer,
            _on_entries: on_entries,
        })
    }
}

impl Drop for ViewWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn latest_intersection_of(entries: &Array) -> Option<bool> {
    let last_index = entries.length().checked_sub(1)?;
    let entry = entries.get(last_index);
    let entry = entry.dyn_into::<IntersectionObserverEntry>().ok()?;
    Some(entry.is_intersecting())
}

fn is_css_animation(animation: &JsValue) -> bool {
    let window = window();
    let Some(constructor) = field_of(&window, "CSSAnimation") else {
        return false;
    };
    let Some(prototype) = field_of(&constructor, "prototype") else {
        return false;
    };
    let prototype = prototype.unchecked_into::<Object>();
    prototype.is_prototype_of(animation)
}

fn iterations_of(animation: &JsValue) -> Option<f64> {
    let effect = field_of(animation, "effect")?;
    let computed_timing = method_of(&effect, "getComputedTiming")?;
    let timing = computed_timing.call0(&effect).ok()?;
    let iterations = field_of(&timing, "iterations")?;
    iterations.as_f64()
}

fn play_state_of(animation: &JsValue) -> Option<String> {
    let play_state = field_of(animation, "playState")?;
    play_state.as_string()
}

fn is_scripted_loop(animation: &JsValue) -> bool {
    if is_css_animation(animation) {
        return false;
    }
    let iterations = iterations_of(animation);
    let is_endless = iterations == Some(f64::INFINITY);
    let play_state = play_state_of(animation);
    let is_running = play_state.as_deref() == Some("running");
    is_endless && is_running
}

fn scripted_loops_of(element: &Element) -> Option<Vec<JsValue>> {
    let get_animations = method_of(element, "getAnimations")?;
    let options = Object::new();
    set_field(&options, "subtree", &JsValue::TRUE)?;
    let animations = get_animations.call1(element, &options).ok()?;
    let animations = animations.dyn_into::<Array>().ok()?;
    let loops = animations.iter().filter(is_scripted_loop);
    Some(loops.collect())
}

fn call_method(target: &JsValue, name: &str) {
    let Some(method) = method_of(target, name) else {
        return;
    };
    let _ = method.call0(target);
}

fn resume_held(held: StoredValue<Vec<JsValue>, LocalStorage>) {
    let animations = held.try_update_value(std::mem::take);
    let animations = animations.unwrap_or_default();
    for animation in animations {
        let play_state = play_state_of(&animation);
        let is_still_held = play_state.as_deref() == Some("paused");
        if is_still_held {
            call_method(&animation, "play");
        }
    }
}

pub fn use_offscreen_pause(region: NodeRef<Div>) -> RwSignal<bool> {
    let is_in_view = RwSignal::new(false);

    Effect::new(move |_| {
        let Some(element) = region.get() else {
            return;
        };
        let report = move |is_on_screen| is_in_view.set(is_on_screen);
        let Some(watch) = ViewWatch::new(&element, VIEW_MARGIN, report) else {
            return;
        };
        let _ = StoredValue::new_local(watch);
    });

    let held = StoredValue::new_local(Vec::<JsValue>::new());
    Effect::new(move |_| {
        let is_on_screen = is_in_view.get();
        let Some(element) = region.get() else {
            return;
        };
        if is_on_screen {
            resume_held(held);
            return;
        }
        let loops = scripted_loops_of(&element);
        let loops = loops.unwrap_or_default();
        for animation in &loops {
            call_method(animation, "pause");
        }
        held.set_value(loops);
    });

    is_in_view
}

pub fn offscreen_attribute_of(is_in_view: bool) -> Option<&'static str> {
    if is_in_view {
        return None;
    }
    Some("")
}
