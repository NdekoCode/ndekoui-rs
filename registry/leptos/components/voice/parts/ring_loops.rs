use leptos::prelude::window;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Object, Reflect};

use super::ring_geometry::{LAP_MS, RingSpec, keyframes_json_of, lap_delay_of, lap_keyframes_of};
use super::ring_pace::{BASE_PACE, rate_of};

const LAND_MS: f64 = 300.0;

const LAND_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const BAR: &str = "[data-bar]";

/// The animations of a ring's bars and the pace they play at.
pub struct RingLoops {
    pub animations: Vec<JsValue>,
    pub pace: i32,
}

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// Calls the method `name` of `object` with `argument`, when it has one.
fn call_method(object: &JsValue, name: &str, argument: &JsValue) {
    let Some(method) = method_of(object, name) else {
        return;
    };
    let _ = method.call1(object, argument);
}

fn property_of(object: &JsValue, name: &str) -> JsValue {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    found.unwrap_or(JsValue::UNDEFINED)
}

/// `element.animate(keyframes, options)`, both written as JSON. `forever`
/// repeats it without end, as `iterations: Infinity`, which JSON cannot
/// write. It is `None` when the page refuses them.
fn animate(element: &Element, keyframes: &str, options: &str, forever: bool) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let options = JSON::parse(options).ok()?;
    let options: Object = options.dyn_into().ok()?;
    if forever {
        let key = JsValue::from_str("iterations");
        let iterations = JsValue::from_f64(f64::INFINITY);
        let _ = Reflect::set(&options, &key, &iterations);
    }
    let animate = method_of(element, "animate")?;
    animate.call2(element, &keyframes, &options).ok()
}

fn bars_of(root: &Element) -> Vec<Element> {
    let Ok(found) = root.query_selector_all(BAR) else {
        return Vec::new();
    };
    let mut bars = Vec::new();
    for index in 0..found.length() {
        let node = found.item(index);
        let bar = node.and_then(|node| node.dyn_into::<Element>().ok());
        if let Some(bar) = bar {
            bars.push(bar);
        }
    }
    bars
}

/// One animation per bar on transform and opacity, all with the same
/// keyframes: the browser's own animation engine plays them, so the page
/// does no work per frame.
pub fn start_ring_loops(root: &Element, spec: RingSpec) -> RingLoops {
    let keyframes = lap_keyframes_of(spec);
    let keyframes = keyframes_json_of(&keyframes);
    let mut animations = Vec::new();
    for (index, bar) in bars_of(root).iter().enumerate() {
        let delay = lap_delay_of(index, spec.bars);
        let options = format!(r#"{{"duration":{LAP_MS},"delay":{delay}}}"#);
        let started = animate(bar, &keyframes, &options, true);
        if let Some(animation) = started {
            animations.push(animation);
        }
    }
    RingLoops {
        animations,
        pace: BASE_PACE,
    }
}

/// Every bar changes speed in the same task, so the peak keeps its shape
/// while the lap gets faster or slower.
pub fn set_lap_pace(loops: &mut RingLoops, pace: i32) {
    if pace == loops.pace {
        return;
    }
    loops.pace = pace;
    let rate = rate_of(pace);
    let rate = JsValue::from_f64(rate);
    for animation in &loops.animations {
        call_method(animation, "updatePlaybackRate", &rate);
    }
}

/// A cancelled animation is left alone: playing or even pausing it would
/// bring it back and hold its bar in a pose its ring has already left.
fn is_cancelled(animation: &JsValue) -> bool {
    let state = property_of(animation, "playState");
    state.as_string().as_deref() == Some("idle")
}

pub fn play_all(animations: &[JsValue]) {
    for animation in animations {
        if !is_cancelled(animation) {
            call_method(animation, "play", &JsValue::UNDEFINED);
        }
    }
}

pub fn pause_all(animations: &[JsValue]) {
    for animation in animations {
        if !is_cancelled(animation) {
            call_method(animation, "pause", &JsValue::UNDEFINED);
        }
    }
}

pub fn cancel_all(animations: &[JsValue]) {
    for animation in animations {
        call_method(animation, "cancel", &JsValue::UNDEFINED);
    }
}

/// A bar's transform and opacity as the page draws them now.
struct Pose {
    transform: String,
    opacity: String,
}

struct Landing {
    target: Element,
    shown: Pose,
}

fn target_of(animation: &JsValue) -> Option<Element> {
    let effect = property_of(animation, "effect");
    let target = property_of(&effect, "target");
    target.dyn_into::<Element>().ok()
}

fn pose_of(element: &Element) -> Pose {
    let styles = window().get_computed_style(element).ok().flatten();
    let Some(styles) = styles else {
        return Pose {
            transform: String::new(),
            opacity: String::new(),
        };
    };
    let transform = styles.get_property_value("transform");
    let opacity = styles.get_property_value("opacity");
    Pose {
        transform: transform.unwrap_or_default(),
        opacity: opacity.unwrap_or_default(),
    }
}

fn landings_of(animations: &[JsValue]) -> Vec<Landing> {
    let mut landings = Vec::new();
    for animation in animations {
        let target = target_of(animation);
        let Some(target) = target else {
            continue;
        };
        if target.is_connected() {
            let shown = pose_of(&target);
            landings.push(Landing { target, shown });
        }
    }
    landings
}

fn pose_json_of(pose: &Pose) -> String {
    let transform = &pose.transform;
    let opacity = &pose.opacity;
    format!(r#"{{"transform":{transform:?},"opacity":{opacity:?}}}"#)
}

/// From the pose its lap left it in, each bar glides back to its resting
/// style, then lets go. The poses are read together, then the laps are
/// dropped, then the resting poses are read together, so the page
/// restyles twice whatever the number of bars.
pub fn land_all(animations: &[JsValue]) {
    let landings = landings_of(animations);
    cancel_all(animations);
    let rests: Vec<Pose> = landings
        .iter()
        .map(|landing| pose_of(&landing.target))
        .collect();
    let options = format!(r#"{{"duration":{LAND_MS},"easing":{LAND_EASING:?}}}"#);
    for (landing, rest) in landings.iter().zip(&rests) {
        let shown = pose_json_of(&landing.shown);
        let rested = pose_json_of(rest);
        let keyframes = format!("[{shown},{rested}]");
        let _ = animate(&landing.target, &keyframes, &options, false);
    }
}
