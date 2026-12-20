use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use js_sys::{Array, Function, Object, Reflect};
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::motion::{
    PageBox, TRAVEL_END, TRAVEL_ORIGIN, Transition, TravelStart, travel_start,
};
use web_sys::Element;

const ANIMATE: &str = "animate";
const GROUP_PART: u64 = 0;

#[derive(Clone, Copy)]
pub struct TravelGroup {
    last_boxes: StoredValue<HashMap<u64, PageBox>>,
    part: u64,
}

impl TravelGroup {
    pub fn part(self, key: &str) -> Self {
        let part = part_number_of(key);
        Self { part, ..self }
    }

    fn last_box(self) -> Option<PageBox> {
        let part = self.part;
        let kept = self
            .last_boxes
            .try_with_value(|boxes| boxes.get(&part).copied());
        kept.flatten()
    }

    fn keep(self, element: &Element) {
        let is_in_page = element.is_connected();
        if !is_in_page {
            return;
        }
        let measured = page_box_of(element);
        let part = self.part;
        let _ = self
            .last_boxes
            .try_update_value(|boxes| boxes.insert(part, measured));
    }
}

fn part_number_of(key: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

pub fn use_travel_group() -> TravelGroup {
    let last_boxes = StoredValue::new(HashMap::new());
    TravelGroup {
        last_boxes,
        part: GROUP_PART,
    }
}

#[derive(Clone, Copy)]
pub struct Travel {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl Travel {
    pub fn node(&self) -> TravelNode {
        TravelNode {
            element: self.element,
        }
    }
}

#[derive(Clone, Copy)]
pub struct TravelNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for TravelNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

#[derive(Clone, Copy)]
pub struct BothNodes<A, B>(pub A, pub B);

impl<E, A, B> NodeRefContainer<E> for BothNodes<A, B>
where
    E: ElementType,
    A: NodeRefContainer<E>,
    B: NodeRefContainer<E>,
{
    fn load(self, element: &Element) {
        self.0.load(element);
        self.1.load(element);
    }
}

pub fn use_travel(group: TravelGroup, transition: impl Into<Signal<Transition>>) -> Travel {
    let transition = transition.into();
    start_travel(group, transition, false)
}

pub fn use_position_travel(
    group: TravelGroup,
    transition: impl Into<Signal<Transition>>,
) -> Travel {
    let transition = transition.into();
    start_travel(group, transition, true)
}

fn start_travel(group: TravelGroup, transition: Signal<Transition>, keeps_size: bool) -> Travel {
    let element = RwSignal::new_local(None);
    Effect::new(move |_| {
        let Some(element) = element.get() else {
            return;
        };
        let current_transition = transition.get_untracked();
        arrive(&element, group, &current_transition, keeps_size);
    });
    on_cleanup(move || {
        let loaded = element.try_get_untracked();
        let Some(element) = loaded.flatten() else {
            return;
        };
        group.keep(&element);
    });
    Travel { element }
}

fn arrive(element: &Element, group: TravelGroup, transition: &Transition, keeps_size: bool) {
    let last = group.last_box();
    let current = page_box_of(element);
    let from = start_box_of(last, current, keeps_size);
    let should_reduce_motion = reduced_motion_now();
    let start = travel_start(from, current, transition, should_reduce_motion);
    let Some(start) = start else {
        return;
    };
    play(element, &start);
}

fn start_box_of(last: Option<PageBox>, current: PageBox, keeps_size: bool) -> Option<PageBox> {
    let kept = last?;
    if !keeps_size {
        return Some(kept);
    }
    let moved = PageBox {
        width: current.width,
        height: current.height,
        ..kept
    };
    Some(moved)
}

fn reduced_motion_now() -> bool {
    let preference = super::page_preference();
    preference.get_untracked()
}

pub(super) fn page_box_of(element: &Element) -> PageBox {
    let rect = element.get_bounding_client_rect();
    let window = window();
    let scroll_left = window.scroll_x().unwrap_or_default();
    let scroll_top = window.scroll_y().unwrap_or_default();
    let viewport_left = rect.left();
    let viewport_top = rect.top();
    PageBox {
        left: viewport_left + scroll_left,
        top: viewport_top + scroll_top,
        width: rect.width(),
        height: rect.height(),
    }
}

fn play(element: &Element, start: &TravelStart) {
    let keyframes = keyframes_of(&start.transform);
    let milliseconds = start.milliseconds;
    let is_playing = animate(element, &keyframes, milliseconds, &start.easing);
    if is_playing {
        return;
    }
    let Some(fallback) = &start.fallback_easing else {
        return;
    };
    let _ = animate(element, &keyframes, milliseconds, fallback);
}

pub(super) fn keyframes_of(transform: &str) -> Array {
    let first = keyframe(transform);
    let last = keyframe(TRAVEL_END);
    Array::of2(&first, &last)
}

fn keyframe(transform: &str) -> Object {
    let frame = Object::new();
    set_text(&frame, "transform", transform);
    set_text(&frame, "transformOrigin", TRAVEL_ORIGIN);
    frame
}

fn animate(element: &Element, keyframes: &Array, milliseconds: f64, easing: &str) -> bool {
    let options = Object::new();
    set_number(&options, "duration", milliseconds);
    set_text(&options, "easing", easing);
    let name = JsValue::from_str(ANIMATE);
    let found = Reflect::get(element, &name);
    let Ok(method) = found else {
        return false;
    };
    let Some(method) = method.dyn_ref::<Function>() else {
        return false;
    };
    let played = method.call2(element, keyframes, &options);
    played.is_ok()
}

pub(super) fn set_text(object: &Object, name: &str, value: &str) {
    let key = JsValue::from_str(name);
    let text = JsValue::from_str(value);
    let _ = Reflect::set(object, &key, &text);
}

pub(super) fn set_number(object: &Object, name: &str, value: f64) {
    let key = JsValue::from_str(name);
    let number = JsValue::from_f64(value);
    let _ = Reflect::set(object, &key, &number);
}
