use std::f64::consts::SQRT_2;
use std::sync::atomic::{AtomicU32, Ordering};

use js_sys::{Array, Function, Object};
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Document, Element, HtmlElement};

use super::reflect::{method_of, promise_of, set_field};
use super::theme::Theme;

const THEME_DURATION_MS: f64 = 500.0;

const THEME_DURATION: &str = "500ms";

const THEME_EASING: &str = "cubic-bezier(0.4, 0, 0.2, 1)";

const REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";

static GENERATION: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy)]
pub struct TransitionOrigin {
    x: f64,
    y: f64,
}

struct Circles {
    point: String,
    full: String,
}

pub fn origin_of(element: &Element) -> TransitionOrigin {
    let bounds = element.get_bounding_client_rect();
    let half_width = bounds.width() / 2.0;
    let half_height = bounds.height() / 2.0;
    let x = bounds.left() + half_width;
    let y = bounds.top() + half_height;
    TransitionOrigin { x, y }
}

pub fn centre_of_viewport() -> TransitionOrigin {
    let (width, height) = viewport_size();
    let x = width / 2.0;
    let y = height / 2.0;
    TransitionOrigin { x, y }
}

fn number_of(value: Result<JsValue, JsValue>) -> f64 {
    let Ok(value) = value else {
        return 0.0;
    };
    value.as_f64().unwrap_or(0.0)
}

fn viewport_size() -> (f64, f64) {
    let window = window();
    let width = number_of(window.inner_width());
    let height = number_of(window.inner_height());
    (width, height)
}

fn circles_from(origin: TransitionOrigin) -> Circles {
    let (width, height) = viewport_size();
    let x_percent = origin.x / width * 100.0;
    let y_percent = origin.y / height * 100.0;
    let at = format!("at {x_percent}% {y_percent}%");
    let distance_to_right = width - origin.x;
    let distance_to_bottom = height - origin.y;
    let farthest_x = origin.x.max(distance_to_right);
    let farthest_y = origin.y.max(distance_to_bottom);
    let radius = farthest_x.hypot(farthest_y);
    let diagonal = width.hypot(height);
    let reference = diagonal / SQRT_2;
    let radius_percent = radius / reference * 100.0;
    let point = format!("circle(0% {at})");
    let full = format!("circle({radius_percent}% {at})");
    Circles { point, full }
}

fn prefers_reduced_motion() -> bool {
    let query = window().match_media(REDUCED_MOTION_QUERY).ok().flatten();
    query.is_some_and(|query| query.matches())
}

fn view_transition_starter(document: &Document) -> Option<Function> {
    let start = method_of(document, "startViewTransition")?;
    if prefers_reduced_motion() {
        return None;
    }
    Some(start)
}

fn style_of(root: &Element) -> web_sys::CssStyleDeclaration {
    root.unchecked_ref::<HtmlElement>().style()
}

fn mark_transition(root: &Element, theme: Theme, point: &str) {
    let _ = root.set_attribute("data-vt", "theme");
    let _ = root.set_attribute("data-vt-theme", theme.as_str());
    let style = style_of(root);
    let _ = style.set_property("--vt-clip-from", point);
    let _ = style.set_property("--vt-duration", THEME_DURATION);
}

fn clear_transition_state(root: &Element, id: u32) {
    let latest = GENERATION.load(Ordering::Relaxed);
    let is_latest = id == latest;
    if !is_latest {
        return;
    }
    let _ = root.remove_attribute("data-vt");
    let _ = root.remove_attribute("data-vt-theme");
    let style = style_of(root);
    let _ = style.remove_property("--vt-clip-from");
    let _ = style.remove_property("--vt-duration");
}

fn animate_circle(root: &Element, circles: &Circles, opens_towards_light: bool) -> Option<JsValue> {
    let mut first = &circles.full;
    let mut last = &circles.point;
    let mut pseudo_element = "::view-transition-old(root)";
    if opens_towards_light {
        first = &circles.point;
        last = &circles.full;
        pseudo_element = "::view-transition-new(root)";
    }
    let first_circle = JsValue::from_str(first);
    let last_circle = JsValue::from_str(last);
    let clip_path = Array::of2(&first_circle, &last_circle);
    let keyframes = Object::new();
    set_field(&keyframes, "clipPath", &clip_path)?;
    let duration = JsValue::from_f64(THEME_DURATION_MS);
    let easing = JsValue::from_str(THEME_EASING);
    let fill = JsValue::from_str("forwards");
    let pseudo_element = JsValue::from_str(pseudo_element);
    let options = Object::new();
    set_field(&options, "duration", &duration)?;
    set_field(&options, "easing", &easing)?;
    set_field(&options, "fill", &fill)?;
    set_field(&options, "pseudoElement", &pseudo_element)?;
    let animate = method_of(root, "animate")?;
    animate.call2(root, &keyframes, &options).ok()
}

fn cancel(animation: &JsValue) {
    let Some(cancel) = method_of(animation, "cancel") else {
        return;
    };
    let _ = cancel.call0(animation);
}

pub fn transition_theme(theme: Theme, apply: impl FnOnce() + 'static, origin: TransitionOrigin) {
    let document = document();
    let starter = view_transition_starter(&document);
    let root = document.document_element();
    let (Some(start), Some(root)) = (starter, root) else {
        apply();
        return;
    };
    let circles = circles_from(origin);
    let opens_towards_light = theme == Theme::Light;
    let previous = GENERATION.fetch_add(1, Ordering::Relaxed);
    let id = previous + 1;
    let marked_root = root.clone();
    let point = circles.point.clone();
    let update = Closure::once_into_js(move || {
        mark_transition(&marked_root, theme, &point);
        apply();
    });
    let Ok(transition) = start.call1(&document, &update) else {
        return;
    };
    let ready = promise_of(&transition, "ready");
    let finished = promise_of(&transition, "finished");
    spawn_local(async move {
        let mut animation = None;
        if let Some(ready) = ready {
            let ready_result = JsFuture::from(ready).await;
            if ready_result.is_ok() {
                animation = animate_circle(&root, &circles, opens_towards_light);
            }
        }
        if let Some(finished) = finished {
            let _ = JsFuture::from(finished).await;
        }
        if let Some(animation) = animation {
            cancel(&animation);
        }
        clear_transition_state(&root, id);
    });
}
