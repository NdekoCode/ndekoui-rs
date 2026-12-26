#![allow(dead_code, reason = "each mark uses only some of the keyframe fields")]

use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys;
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Array, Function, JSON, Object, Reflect};

const LAND_MS: f64 = 220.0;

const LAND_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const PLAY: &str = "play";
const PAUSE: &str = "pause";
const CANCEL: &str = "cancel";
const ANIMATE: &str = "animate";
const IDLE: &str = "idle";

#[derive(Clone, Debug, Default)]
pub struct Frame<'a> {
    pub transform: Option<String>,
    pub opacity: Option<f64>,
    pub offset: f64,
    pub easing: Option<&'a str>,
}

#[derive(Clone, Debug)]
pub struct LoopSpec {
    pub selector: &'static str,
    pub index: usize,
    pub keyframes: String,
    pub fallback: Option<String>,
    pub duration_ms: f64,
    pub delay_ms: f64,
}

fn frame_json(frame: &Frame<'_>) -> String {
    let mut fields = Vec::new();
    if let Some(transform) = &frame.transform {
        let field = format!("\"transform\":\"{transform}\"");
        fields.push(field);
    }
    if let Some(opacity) = frame.opacity {
        let field = format!("\"opacity\":{opacity}");
        fields.push(field);
    }
    let offset = format!("\"offset\":{}", frame.offset);
    fields.push(offset);
    if let Some(easing) = frame.easing {
        let field = format!("\"easing\":\"{easing}\"");
        fields.push(field);
    }
    let body = fields.join(",");
    format!("{{{body}}}")
}

pub fn keyframes_json(frames: &[Frame<'_>]) -> String {
    let objects: Vec<String> = frames.iter().map(frame_json).collect();
    let body = objects.join(",");
    format!("[{body}]")
}

pub fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

pub fn set_value(object: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

fn call(object: &JsValue, name: &str) {
    let Some(method) = method_of(object, name) else {
        return;
    };
    let _ = method.call0(object);
}

fn call_each(objects: &[JsValue], name: &str) {
    for object in objects {
        call(object, name);
    }
}

fn is_cancelled(animation: &JsValue) -> bool {
    let key = JsValue::from_str("playState");
    let state = Reflect::get(animation, &key).ok();
    let state = state.and_then(|state| state.as_string());
    state.as_deref() == Some(IDLE)
}

fn method_name_of(is_playing: bool) -> &'static str {
    if is_playing {
        return PLAY;
    }
    PAUSE
}

pub fn hold_or_play(animations: &[JsValue], is_playing: bool) {
    let name = method_name_of(is_playing);
    for animation in animations {
        let cancelled = is_cancelled(animation);
        if cancelled {
            continue;
        }
        call(animation, name);
    }
}

fn element_of(root: &Element, spec: &LoopSpec) -> Option<Element> {
    let query = method_of(root, "querySelectorAll")?;
    let selector = JsValue::from_str(spec.selector);
    let found = query.call1(root, &selector).ok()?;
    let index = u32::try_from(spec.index).ok()?;
    let element = Reflect::get_u32(&found, index).ok()?;
    element.dyn_into::<Element>().ok()
}

pub fn play_keyframes(element: &Element, keyframes: &str, options: &Object) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let animate = method_of(element, ANIMATE)?;
    animate.call2(element, &keyframes, options).ok()
}

fn animate_forever(element: &Element, keyframes: &str, spec: &LoopSpec) -> Option<JsValue> {
    let options = Object::new();
    let duration = JsValue::from_f64(spec.duration_ms);
    set_value(&options, "duration", &duration);
    let delay = JsValue::from_f64(spec.delay_ms);
    set_value(&options, "delay", &delay);
    let iterations = JsValue::from_f64(f64::INFINITY);
    set_value(&options, "iterations", &iterations);
    play_keyframes(element, keyframes, &options)
}

fn animate_fallback(element: &Element, spec: &LoopSpec) -> Option<JsValue> {
    let fallback = spec.fallback.as_deref()?;
    animate_forever(element, fallback, spec)
}

pub fn start_loops(root: &Element, specs: &[LoopSpec]) -> Vec<JsValue> {
    let mut started = Vec::new();
    for spec in specs {
        let Some(element) = element_of(root, spec) else {
            continue;
        };
        let played = animate_forever(&element, &spec.keyframes, spec);
        let played = played.or_else(|| animate_fallback(&element, spec));
        let Some(animation) = played else {
            continue;
        };
        started.push(animation);
    }
    started
}

fn target_of(animation: &JsValue) -> Option<Element> {
    let effect_key = JsValue::from_str("effect");
    let effect = Reflect::get(animation, &effect_key).ok()?;
    let target_key = JsValue::from_str("target");
    let target = Reflect::get(&effect, &target_key).ok()?;
    target.dyn_into::<Element>().ok()
}

fn pose_of(element: &Element) -> Option<Object> {
    let window = web_sys::window()?;
    let styles = window.get_computed_style(element).ok()??;
    let transform = styles.get_property_value("transform").ok()?;
    let opacity = styles.get_property_value("opacity").ok()?;
    let pose = Object::new();
    let transform = JsValue::from_str(&transform);
    set_value(&pose, "transform", &transform);
    let opacity = JsValue::from_str(&opacity);
    set_value(&pose, "opacity", &opacity);
    Some(pose)
}

fn land(animation: &JsValue) {
    let Some(target) = target_of(animation) else {
        call(animation, CANCEL);
        return;
    };
    let is_connected = target.is_connected();
    if !is_connected {
        call(animation, CANCEL);
        return;
    }
    let shown = pose_of(&target);
    call(animation, CANCEL);
    let rest = pose_of(&target);
    let (Some(shown), Some(rest)) = (shown, rest) else {
        return;
    };
    let keyframes = Array::of2(&shown, &rest);
    let options = Object::new();
    let duration = JsValue::from_f64(LAND_MS);
    set_value(&options, "duration", &duration);
    let easing = JsValue::from_str(LAND_EASING);
    set_value(&options, "easing", &easing);
    let Some(animate) = method_of(&target, ANIMATE) else {
        return;
    };
    let _ = animate.call2(&target, &keyframes, &options);
}

pub fn cancel_all(animations: &[JsValue]) {
    call_each(animations, CANCEL);
}

pub fn land_all(animations: &[JsValue]) {
    for animation in animations {
        land(animation);
    }
}
