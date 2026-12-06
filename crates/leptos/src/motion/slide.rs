//! Slides the children of an element to their new places when its layout
//! changes, as motion's `layout='position'` with a `layoutDependency` does.
//! The children are measured before the page changes. Once it has, each
//! child still in the flow starts where it stood and slides to its new
//! place with the Web Animations API, so its inline style stays the
//! render's. A child that just came in, or one popped out of the flow while
//! it leaves, does not slide. A slide caught by the next one restarts from
//! where it was drawn.
//!
//! ```ignore
//! let slide = use_layout_slide();
//! Effect::new(move |_| {
//!     let next = layout.get();
//!     if next != shown.get_untracked() {
//!         // Before the page shows the new layout:
//!         slide.slide_on_change(transition, should_reduce_motion.get_untracked());
//!     }
//!     shown.set(next);
//! });
//! view! { <span node_ref=slide.node()>...</span> }
//! ```
//!
//! Elements spread over several lists slide together as the items of one
//! slide, as motion's `layout='position'` elements in a `LayoutGroup`: each
//! hands `slide.item()` to its `node_ref`, and slides on its own from where
//! the page drew it. Give no item a parent that slides too.

use js_sys::{Array, Function, Object, Reflect};
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::motion::{PageBox, Transition, TravelStart, travel_start};
use web_sys::Element;

use super::pop::position_of;
use super::travel::{keyframes_of, page_box_of, set_number, set_text};

/// The `id` of the animations a slide plays, so the next slide finds them.
const SLIDE_ID: &str = "ndekoui-slide";
/// The position of a child popped out of the flow.
const ABSOLUTE: &str = "absolute";
const ANIMATE: &str = "animate";
const GET_ANIMATIONS: &str = "getAnimations";
const CANCEL: &str = "cancel";
const ID: &str = "id";

/// The element whose children slide: hand `node()` to its `node_ref`.
/// Elements anywhere in the page slide with them when they hand `item()`
/// to their `node_ref`.
#[derive(Clone, Copy)]
pub struct LayoutSlide {
    container: RwSignal<Option<Element>, LocalStorage>,
    items: StoredValue<Vec<Element>, LocalStorage>,
}

impl LayoutSlide {
    /// What the element's `node_ref` takes.
    pub fn node(&self) -> LayoutSlideNode {
        LayoutSlideNode {
            container: self.container,
        }
    }

    /// What the `node_ref` of an element that slides as an item takes.
    pub fn item(&self) -> LayoutSlideItem {
        LayoutSlideItem { items: self.items }
    }

    /// Call it before the page shows a new layout. It measures the
    /// children where they stand, then, in the next animation frame, once
    /// the page has changed, slides each one from there to its new place
    /// with `transition`. Nothing moves under reduced motion.
    pub fn slide_on_change(&self, transition: Transition, should_reduce_motion: bool) {
        if should_reduce_motion {
            return;
        }
        let milliseconds = transition.milliseconds();
        let has_duration = milliseconds > 0.0;
        if !has_duration {
            return;
        }
        let container = self.container.try_get_untracked();
        let container = container.flatten();
        let mut measured = Vec::new();
        if let Some(container) = container {
            measured = measured_children(&container);
        }
        let items = self.items.try_update_value(drop_detached);
        let items = items.unwrap_or_default();
        let measured_items = measured_elements(items);
        measured.extend(measured_items);
        // Runs once the page shows the new layout, before it is painted.
        request_animation_frame(move || slide_children(measured, &transition));
    }
}

/// What the element's `node_ref` takes.
#[derive(Clone, Copy)]
pub struct LayoutSlideNode {
    container: RwSignal<Option<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for LayoutSlideNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.container.set(Some(loaded));
    }
}

/// What the `node_ref` of an element that slides as an item takes.
#[derive(Clone, Copy)]
pub struct LayoutSlideItem {
    items: StoredValue<Vec<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for LayoutSlideItem {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.items.update_value(|items| items.push(loaded));
    }
}

/// Starts the slides of an element's children.
pub fn use_layout_slide() -> LayoutSlide {
    let container = RwSignal::new_local(None);
    let items = StoredValue::new_local(Vec::new());
    LayoutSlide { container, items }
}

/// Forgets the items the page no longer has, and gives the others.
fn drop_detached(items: &mut Vec<Element>) -> Vec<Element> {
    items.retain(|item| item.is_connected());
    items.clone()
}

/// Each element, where the page draws it now, slides included.
fn measured_elements(elements: Vec<Element>) -> Vec<(Element, PageBox)> {
    let mut measured = Vec::new();
    for element in elements {
        let drawn = page_box_of(&element);
        measured.push((element, drawn));
    }
    measured
}

/// Each child of `container`, where the page draws it now, slides
/// included.
fn measured_children(container: &Element) -> Vec<(Element, PageBox)> {
    let mut measured = Vec::new();
    let mut child = container.first_element_child();
    while let Some(element) = child {
        let drawn = page_box_of(&element);
        child = element.next_element_sibling();
        measured.push((element, drawn));
    }
    measured
}

/// Slides each measured child that is still in the flow from where it
/// stood to its new place, keeping its new size, as `layout='position'`.
fn slide_children(measured: Vec<(Element, PageBox)>, transition: &Transition) {
    for (element, last) in measured {
        let is_in_page = element.is_connected();
        if !is_in_page {
            continue;
        }
        let position = position_of(&element);
        let is_popped = position == ABSOLUTE;
        if is_popped {
            continue;
        }
        cancel_slides(&element);
        let current = page_box_of(&element);
        let from = PageBox {
            width: current.width,
            height: current.height,
            ..last
        };
        let start = travel_start(Some(from), current, transition, false);
        let Some(start) = start else {
            continue;
        };
        play(&element, &start);
    }
}

/// Plays the slide. An engine without `linear()` refuses a spring's curve,
/// and plays the ease-out motion hands such an engine instead.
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

/// Plays `keyframes` on the element with the Web Animations API, under the
/// slides' `id`. It is false when the engine refuses them, or has no such
/// API.
fn animate(element: &Element, keyframes: &Array, milliseconds: f64, easing: &str) -> bool {
    let options = Object::new();
    set_number(&options, "duration", milliseconds);
    set_text(&options, "easing", easing);
    set_text(&options, ID, SLIDE_ID);
    let Some(method) = method_of(element, ANIMATE) else {
        return false;
    };
    let played = method.call2(element, keyframes, &options);
    played.is_ok()
}

/// Stops the slide the element is still playing, so the next one starts
/// from its own place.
fn cancel_slides(element: &Element) {
    let Some(method) = method_of(element, GET_ANIMATIONS) else {
        return;
    };
    let Ok(found) = method.call0(element) else {
        return;
    };
    let animations = Array::from(&found);
    for animation in animations.iter() {
        let is_slide = is_slide(&animation);
        if !is_slide {
            continue;
        }
        let Some(cancel) = method_of(&animation, CANCEL) else {
            continue;
        };
        let _ = cancel.call0(&animation);
    }
}

fn is_slide(animation: &JsValue) -> bool {
    let key = JsValue::from_str(ID);
    let id = Reflect::get(animation, &key);
    let Ok(id) = id else {
        return false;
    };
    let id = id.as_string();
    id.as_deref() == Some(SLIDE_ID)
}

/// The method `name` of a JavaScript object, if it has one.
pub(super) fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    let value = found.ok()?;
    value.dyn_into::<Function>().ok()
}
