use js_sys::{Array, Function, Object, Reflect};
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::motion::{PageBox, Transition, TravelStart, travel_start};
use web_sys::Element;

use super::pop::position_of;
use super::travel::{keyframes_of, page_box_of, set_number, set_text};

const SLIDE_ID: &str = "ndekoui-slide";
const ABSOLUTE: &str = "absolute";
const ANIMATE: &str = "animate";
const GET_ANIMATIONS: &str = "getAnimations";
const CANCEL: &str = "cancel";
const ID: &str = "id";

#[derive(Clone, Copy)]
pub struct LayoutSlide {
    container: RwSignal<Option<Element>, LocalStorage>,
    items: StoredValue<Vec<Element>, LocalStorage>,
}

impl LayoutSlide {
    pub fn node(&self) -> LayoutSlideNode {
        LayoutSlideNode {
            container: self.container,
        }
    }

    pub fn item(&self) -> LayoutSlideItem {
        LayoutSlideItem { items: self.items }
    }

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
        request_animation_frame(move || slide_children(measured, &transition));
    }
}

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

pub fn use_layout_slide() -> LayoutSlide {
    let container = RwSignal::new_local(None);
    let items = StoredValue::new_local(Vec::new());
    LayoutSlide { container, items }
}

fn drop_detached(items: &mut Vec<Element>) -> Vec<Element> {
    items.retain(|item| item.is_connected());
    items.clone()
}

fn measured_elements(elements: Vec<Element>) -> Vec<(Element, PageBox)> {
    let mut measured = Vec::new();
    for element in elements {
        let drawn = page_box_of(&element);
        measured.push((element, drawn));
    }
    measured
}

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

pub(super) fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    let value = found.ok()?;
    value.dyn_into::<Function>().ok()
}
