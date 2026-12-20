use std::collections::HashMap;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, JSON, Object, Reflect};
use leptos::web_sys::{Element, HtmlElement, HtmlImageElement};
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const DEFAULT_DISTANCE: f64 = 80.0;

const DEFAULT_MAX_VISIBLE: usize = 5;

/// How long an image stays when `lifetime` is not given, in milliseconds.
const DEFAULT_LIFETIME: u64 = 900;

const EASE_OUT_STRONG: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const ENTER_MS: f64 = 240.0;

const EXIT_MS: f64 = 200.0;

const ENTER_KEYFRAMES: &str =
    r#"[{"opacity":0,"transform":"scale(0.9)"},{"opacity":1,"transform":"scale(1)"}]"#;

const EXIT_KEYFRAMES: &str = r#"[{"opacity":0,"transform":"scale(0.82)"}]"#;

const ROOT_CLASS: &str = "relative isolate overflow-hidden";

const IMAGE_CLASS: &str = "h-40 w-32 max-w-none -translate-x-1/2 -translate-y-1/2 rounded-lg object-cover shadow-[0_1px_2px_rgb(0_0_0/0.08)]";

/// An image the trail draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageTrailImage {
    pub src: String,
}

/// Where the trail stands.
#[derive(Default)]
struct TrailState {
    /// Where the last image was dropped, until the pointer leaves.
    last: Option<(f64, f64)>,
    spawn_count: usize,
    /// What retires the image of each slot.
    timers: HashMap<usize, Timer>,
}

/// Twice the images shown at once: a leaving image keeps its slot.
fn slot_count_of(max_visible: usize) -> usize {
    max_visible * 2
}

fn has_moved_far_enough(last: Option<(f64, f64)>, x: f64, y: f64, distance: f64) -> bool {
    let Some((last_x, last_y)) = last else {
        return true;
    };
    let across = x - last_x;
    let down = y - last_y;
    across.hypot(down) >= distance
}

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

fn set_property(object: &JsValue, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

/// Plays `keyframes`, written as JSON, and holds the last one.
fn play(slot: &Element, keyframes: &str, duration_ms: f64) {
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let options = Object::new();
    let duration = JsValue::from_f64(duration_ms);
    set_property(&options, "duration", &duration);
    let easing = JsValue::from_str(EASE_OUT_STRONG);
    set_property(&options, "easing", &easing);
    let fill = JsValue::from_str("forwards");
    set_property(&options, "fill", &fill);
    if let Some(animate) = method_of(slot, "animate") {
        let _ = animate.call2(slot, &keyframes, &options);
    }
}

fn retire(slot: &Element) {
    play(slot, EXIT_KEYFRAMES, EXIT_MS);
}

/// Cancels what the slot plays: it is hidden again.
fn settle(slot: &Element) {
    let Some(get_animations) = method_of(slot, "getAnimations") else {
        return;
    };
    let Ok(animations) = get_animations.call0(slot) else {
        return;
    };
    let animations: Array = animations.unchecked_into();
    for animation in animations.iter() {
        if let Some(cancel) = method_of(&animation, "cancel") {
            let _ = cancel.call0(&animation);
        }
    }
}

fn swap_source(slot: &Element, src: &str) {
    let Some(picture) = slot.first_element_child() else {
        return;
    };
    let current = picture.get_attribute("src");
    let is_same_source = current.as_deref() == Some(src);
    if !is_same_source {
        let _ = picture.set_attribute("src", src);
    }
}

fn place(slot: &HtmlElement, x: f64, y: f64, spawn_index: usize) {
    let style = slot.style();
    let translate = format!("{x}px {y}px");
    let _ = style.set_property("translate", &translate);
    let level = spawn_index + 1;
    let _ = style.set_property("z-index", &level.to_string());
}

fn preload(images: &[ImageTrailImage]) {
    for image in images {
        if let Ok(picture) = HtmlImageElement::new() {
            picture.set_src(&image.src);
        }
    }
}

/// Images dropped behind the pointer as it crosses the area, each leaving
/// after a while or once enough others follow. Touch and reduced motion
/// draw none.
#[component]
pub fn ImageTrail(
    /// The images, in the order the trail draws them.
    #[prop(into)]
    images: Signal<Vec<ImageTrailImage>>,
    /// What the area shows over the trail.
    #[prop(optional)]
    children: Option<Children>,
    /// Classes of the area.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes of each image, such as its size.
    #[prop(into, optional)]
    image_class: MaybeProp<String>,
    /// How far the pointer moves between two images, in pixels.
    #[prop(into, default = Signal::stored(DEFAULT_DISTANCE))]
    distance: Signal<f64>,
    /// The most images shown at once.
    #[prop(into, default = Signal::stored(DEFAULT_MAX_VISIBLE))]
    max_visible: Signal<usize>,
    /// How long each image stays, in milliseconds.
    #[prop(into, default = Signal::stored(DEFAULT_LIFETIME))]
    lifetime: Signal<u64>,
    /// Keeps the last images where they landed.
    #[prop(into, optional)]
    persist: Signal<bool>,
) -> impl IntoView {
    let container = NodeRef::<Div>::new();
    let layer = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = StoredValue::new(TrailState::default());
    let slot_count = Memo::new(move |_| slot_count_of(max_visible.get()));
    // Starts the trail afresh each time what it follows changes. Effects
    // run after mount, and never on the server.
    Effect::new(move |_| {
        distance.track();
        lifetime.track();
        persist.track();
        slot_count.track();
        let Some(layer) = layer.get() else {
            return;
        };
        if should_reduce_motion.get() {
            return;
        }
        images.with(|images| preload(images));
        on_cleanup(move || {
            let ended = state.try_update_value(std::mem::take);
            let ended = ended.unwrap_or_default();
            for timer in ended.timers.into_values() {
                timer.clear();
            }
            let slots = layer.children();
            for position in 0..slots.length() {
                if let Some(slot) = slots.item(position) {
                    settle(&slot);
                }
            }
        });
    });
    let slot_at = move |spawn_index: usize| {
        let layer = layer.get_untracked()?;
        let slot_index = spawn_index % slot_count.get_untracked();
        let slot = layer.children().item(slot_index as u32)?;
        let slot: HtmlElement = slot.unchecked_into();
        Some((slot_index, slot))
    };
    let schedule_retire = move |slot_index: usize, slot: HtmlElement| {
        let timer = start_timeout(move || retire(&slot), lifetime.get_untracked());
        state.update_value(|state| {
            state.timers.insert(slot_index, timer);
        });
    };
    let spawn = move |x: f64, y: f64| {
        let spawn_index = state.with_value(|state| state.spawn_count);
        let Some((slot_index, slot)) = slot_at(spawn_index) else {
            return;
        };
        let src = images.with_untracked(|images| {
            let image = &images[spawn_index % images.len()];
            image.src.clone()
        });
        // The slot's last image has nothing left to wait for.
        let waiting = state
            .try_update_value(|state| state.timers.remove(&slot_index))
            .flatten();
        if let Some(timer) = waiting {
            timer.clear();
        }
        settle(&slot);
        swap_source(&slot, &src);
        place(&slot, x, y, spawn_index);
        play(&slot, ENTER_KEYFRAMES, ENTER_MS);
        let pushed_out = spawn_index.checked_sub(max_visible.get_untracked());
        if let Some((_, slot)) = pushed_out.and_then(slot_at) {
            retire(&slot);
        }
        if !persist.get_untracked() {
            schedule_retire(slot_index, slot);
        }
        state.update_value(|state| state.spawn_count = spawn_index + 1);
    };
    let handle_pointer_move = move |event: ev::PointerEvent| {
        let is_touch = event.pointer_type() == "touch";
        let has_images = images.with_untracked(|images| !images.is_empty());
        let is_still = should_reduce_motion.get_untracked() || !has_images;
        if is_touch || is_still {
            return;
        }
        let Some(container) = container.get_untracked() else {
            return;
        };
        let bounds = container.get_bounding_client_rect();
        let x = f64::from(event.client_x()) - bounds.left();
        let y = f64::from(event.client_y()) - bounds.top();
        let last = state.with_value(|state| state.last);
        let should_spawn = has_moved_far_enough(last, x, y, distance.get_untracked());
        if !should_spawn {
            return;
        }
        state.update_value(|state| state.last = Some((x, y)));
        spawn(x, y);
    };
    let handle_pointer_leave = move |_: ev::PointerEvent| {
        state.update_value(|state| state.last = None);
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let picture_class = move || {
        let caller_class = image_class.get().unwrap_or_default();
        cn(&[IMAGE_CLASS, &caller_class])
    };

    view! {
        <div
            node_ref=container
            class=root_class
            on:pointermove=handle_pointer_move
            on:pointerleave=handle_pointer_leave
        >
            <div
                node_ref=layer
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 z-0 overflow-hidden"
            >
                <For each=move || 0..slot_count.get() key=|slot_index| *slot_index let:_slot_index>
                    <div class="absolute top-0 left-0 opacity-0">
                        <img alt="" draggable="false" decoding="async" class=picture_class />
                    </div>
                </For>
            </div>
            <div class="relative z-10">{children.map(|children| children())}</div>
        </div>
    }
}
