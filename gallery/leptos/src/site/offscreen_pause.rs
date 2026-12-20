//! Holds a region's looping animations while it is off screen, as
//! `app/_site/use-offscreen-pause.ts` does. With an observer on the page, the
//! browser runs a frame of main-thread work for every frame of a running
//! animation, on screen or not. So a region off screen holds its loops: the
//! CSS ones through `data-offscreen` (see `style/main.css`), the scripted
//! ones by pausing them here.
//!
//! The region counts as on screen from 100px above the window to 100px below
//! it, as ndekoui's `useInView(ref, { margin: '100px 0px' })` sets it, and as
//! off screen until the observer first reports, as there too. The Web
//! Animations API is reached through `js_sys::Reflect`, because web-sys
//! keeps it behind its unstable APIs.

use js_sys::{Array, Object};
use leptos::html::Div;
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit};

use super::reflect::{field_of, method_of, set_field};

const VIEW_MARGIN: &str = "100px 0px";

/// An intersection observer that stops watching when it is dropped.
pub struct ViewWatch {
    observer: IntersectionObserver,
    _on_entries: Closure<dyn FnMut(Array)>,
}

impl ViewWatch {
    /// Watches `element` until it is `margin` away from the window, and tells
    /// `on_change` whether it is on screen, at first and at each change.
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

/// Whether the latest entry of a report shows the region on screen.
fn latest_intersection_of(entries: &Array) -> Option<bool> {
    let last_index = entries.length().checked_sub(1)?;
    let entry = entries.get(last_index);
    let entry = entry.dyn_into::<IntersectionObserverEntry>().ok()?;
    Some(entry.is_intersecting())
}

/// Whether `animation` is a `CSSAnimation`: the stylesheet holds those.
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

/// `animation.effect.getComputedTiming().iterations`, when it has an effect.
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

/// An endless animation started from script, running now.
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

/// The scripted loops running in `element` and in what it holds.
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

/// Plays again the loops held off screen that nothing else paused or ended
/// since.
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

/// Watches whether `region` is on screen, holds its scripted loops while it
/// is not, and tells whether it is.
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
        // Kept until this effect runs again or goes away: the watch is then
        // dropped, which stops it.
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

/// The attribute the stylesheet reads: present while the region is off
/// screen.
pub fn offscreen_attribute_of(is_in_view: bool) -> Option<&'static str> {
    if is_in_view {
        return None;
    }
    Some("")
}
