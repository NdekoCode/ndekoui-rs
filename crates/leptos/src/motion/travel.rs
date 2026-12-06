//! The travelling indicator for Leptos, as motion's `layoutId` moves one:
//! the active choice of a group draws the indicator, and when the choice
//! changes, the new indicator starts where the last one was drawn and
//! travels to its own place.
//!
//! ```ignore
//! // Once per group, as React's `useId()` gives the `layoutId`:
//! let travel = use_travel_group();
//! // In the component that draws the indicator in the active choice:
//! let indicator = use_travel(travel, transition);
//! view! { <span node_ref=indicator.node() class="absolute inset-0"></span> }
//! ```
//!
//! The choice draws that component under a condition, such as
//! `move || is_active.get().then(...)` or a `Show`. The condition cleans
//! its owner before the page loses the element, and that is when the group
//! reads where the leaving indicator stands, as motion reads it before
//! React removes it. The new indicator travels with the Web Animations API,
//! so its inline style stays the render's, and nothing runs once it has
//! arrived.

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

/// The Web Animations method that plays keyframes on an element.
const ANIMATE: &str = "animate";
/// The part of a group that is the group itself.
const GROUP_PART: u64 = 0;

/// A group of choices that share one travelling indicator, as one
/// `layoutId`: it keeps where its last indicator was drawn.
#[derive(Clone, Copy)]
pub struct TravelGroup {
    /// The last box of the group and of each of its parts.
    last_boxes: StoredValue<HashMap<u64, PageBox>>,
    part: u64,
}

impl TravelGroup {
    /// The group of one item of a list, as a `layoutId` made from the
    /// item's `key`: each part keeps its own last box, so an item that
    /// moves to another list travels from where it stood.
    pub fn part(self, key: &str) -> Self {
        let part = part_number_of(key);
        Self { part, ..self }
    }

    /// Where the group's last indicator was drawn before the page lost it.
    fn last_box(self) -> Option<PageBox> {
        let part = self.part;
        let kept = self
            .last_boxes
            .try_with_value(|boxes| boxes.get(&part).copied());
        kept.flatten()
    }

    /// Keeps where `element` stands, while the page still has it.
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

/// The number of a part, from its key: the same key gives the same
/// number.
fn part_number_of(key: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

/// Starts a group of choices that share one travelling indicator, once per
/// group, as React's `useId()` gives the group its `layoutId`. Hand it to
/// the component that draws the indicator, for example through a context.
pub fn use_travel_group() -> TravelGroup {
    let last_boxes = StoredValue::new(HashMap::new());
    TravelGroup {
        last_boxes,
        part: GROUP_PART,
    }
}

/// The indicator of a group, drawn in the active choice: hand `node()` to
/// its element's `node_ref`.
#[derive(Clone, Copy)]
pub struct Travel {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl Travel {
    /// What the indicator's `node_ref` takes.
    pub fn node(&self) -> TravelNode {
        TravelNode {
            element: self.element,
        }
    }
}

/// What an indicator's `node_ref` takes.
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

/// Two `node_ref` takers on one element, such as an indicator's travel and
/// its presence: the element loads into both.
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

/// Draws the indicator of `group` on the element that takes `node()`. Once
/// the page has it, it travels with `transition` from where the group's
/// last indicator was drawn. It shows at once in its place when it is the
/// group's first, or with reduced motion. When its component goes away, the
/// group keeps where it stood, for the next one.
pub fn use_travel(group: TravelGroup, transition: impl Into<Signal<Transition>>) -> Travel {
    let transition = transition.into();
    start_travel(group, transition, false)
}

/// Draws the indicator of `group` as `use_travel` does, but it keeps its
/// own size as it travels and only its position moves, as an element with
/// `layout='position'` and a `layoutId`.
pub fn use_position_travel(
    group: TravelGroup,
    transition: impl Into<Signal<Transition>>,
) -> Travel {
    let transition = transition.into();
    start_travel(group, transition, true)
}

/// Starts an indicator's travel; it keeps its own size when `keeps_size`.
fn start_travel(group: TravelGroup, transition: Signal<Transition>, keeps_size: bool) -> Travel {
    let element = RwSignal::new_local(None);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = element.get() else {
            return;
        };
        let current_transition = transition.get_untracked();
        arrive(&element, group, &current_transition, keeps_size);
    });
    // Runs while the page still has the element.
    on_cleanup(move || {
        let loaded = element.try_get_untracked();
        let Some(element) = loaded.flatten() else {
            return;
        };
        group.keep(&element);
    });
    Travel { element }
}

/// Plays the travel of an indicator the page has just drawn.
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

/// Where the travel starts: the last indicator's box, with the element's
/// own size when only its position moves.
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

/// The page's reduced motion setting, read as the travel starts, as motion
/// reads it for a layout animation.
fn reduced_motion_now() -> bool {
    let preference = super::page_preference();
    preference.get_untracked()
}

/// Where the page draws `element`, from the top left corner of the
/// document.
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

/// Plays the travel. An engine without `linear()` refuses a spring's
/// curve, and plays the ease-out motion hands such an engine instead.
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

/// From the start transform to the element's own place, both around the
/// top left corner.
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

/// Plays `keyframes` on the element with the Web Animations API. It is
/// false when the engine refuses them, or has no such API.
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
