use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};

const FILL: [&str; 2] = ["scaleX(0)", "scaleX(1)"];

const PAUSED: &str = "paused";

const RUNNING: &str = "running";

/// The fill of the current slide's bar, and the closure its end runs.
struct SlideFill {
    animation: JsValue,
    _on_finish: Closure<dyn Fn()>,
}

impl Drop for SlideFill {
    fn drop(&mut self) {
        let on_finish = JsValue::from_str("onfinish");
        let _ = Reflect::set(&self.animation, &on_finish, &JsValue::NULL);
        call_method(&self.animation, "cancel");
    }
}

fn call_method(target: &JsValue, name: &str) {
    let key = JsValue::from_str(name);
    let Ok(method) = Reflect::get(target, &key) else {
        return;
    };
    let Some(method) = method.dyn_ref::<Function>() else {
        return;
    };
    let _ = method.call0(target);
}

fn set_field(target: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(target, &key, value);
}

fn keyframes() -> Array {
    let keyframes = Array::new();
    for transform in FILL {
        let keyframe = Object::new();
        let value = JsValue::from_str(transform);
        set_field(&keyframe, "transform", &value);
        keyframes.push(&keyframe);
    }
    keyframes
}

fn options_of(duration_ms: f64) -> Object {
    let options = Object::new();
    let duration = JsValue::from_f64(duration_ms);
    let easing = JsValue::from_str("linear");
    let fill = JsValue::from_str("forwards");
    set_field(&options, "duration", &duration);
    set_field(&options, "easing", &easing);
    set_field(&options, "fill", &fill);
    options
}

/// Starts the fill paused, with `on_end` at its finish. It is `None` when the engine has no Web
/// Animations.
fn start_fill(element: &JsValue, duration_ms: f64, on_end: Callback<()>) -> Option<SlideFill> {
    let key = JsValue::from_str("animate");
    let animate = Reflect::get(element, &key).ok()?;
    let animate = animate.dyn_into::<Function>().ok()?;
    let keyframes = keyframes();
    let options = options_of(duration_ms);
    let animation = animate.call2(element, &keyframes, &options).ok()?;
    call_method(&animation, "pause");
    let on_finish = Closure::<dyn Fn()>::new(move || on_end.run(()));
    let on_finish_key = JsValue::from_str("onfinish");
    let _ = Reflect::set(&animation, &on_finish_key, on_finish.as_ref());
    Some(SlideFill {
        animation,
        _on_finish: on_finish,
    })
}

fn play_state_of(animation: &JsValue) -> Option<String> {
    let key = JsValue::from_str("playState");
    let state = Reflect::get(animation, &key).ok()?;
    state.as_string()
}

/// Plays a held fill when the clock runs, and holds a playing one when it stops.
fn follow_running(fill: &SlideFill, is_running: bool) {
    let state = play_state_of(&fill.animation);
    let is_paused = state.as_deref() == Some(PAUSED);
    let is_playing = state.as_deref() == Some(RUNNING);
    let should_play = is_running && is_paused;
    if should_play {
        call_method(&fill.animation, "play");
        return;
    }
    let should_hold = !is_running && is_playing;
    if should_hold {
        call_method(&fill.animation, "pause");
    }
}

/// The time a slide has left is the fill of its bar: a Web Animation on the compositor, so a slide
/// that waits costs no script at all, and a held one costs nothing. Its end moves the carousel on.
/// A new `slide_key` starts a new fill; while `is_running` is false the fill stops where it is and
/// goes on from there.
pub fn use_slide_clock(
    fill: NodeRef<Span>,
    slide_key: Signal<&'static str>,
    is_rotating: Signal<bool>,
    is_running: Signal<bool>,
    duration_ms: f64,
    on_end: Callback<()>,
) {
    let playing = StoredValue::new_local(None::<SlideFill>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let element = fill.get();
        slide_key.track();
        let is_rotating = is_rotating.get();
        playing.set_value(None);
        let Some(element) = element else {
            return;
        };
        if !is_rotating {
            return;
        }
        let started = start_fill(element.as_ref(), duration_ms, on_end);
        let Some(started) = started else {
            return;
        };
        follow_running(&started, is_running.get_untracked());
        playing.set_value(Some(started));
    });
    Effect::new(move |_| {
        let is_running = is_running.get();
        playing.with_value(|playing| {
            if let Some(playing) = playing {
                follow_running(playing, is_running);
            }
        });
    });
}
