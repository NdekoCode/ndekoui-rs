use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Function, JSON, Object, Reflect};
use leptos::web_sys::{Element, PointerEvent};
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{BothNodes, MeasuredSize, use_measured_size};
use ndekoui_leptos::use_prefers_reduced_motion;

/// The way the track runs.
#[allow(dead_code, reason = "an app slides its track one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum InfiniteSliderDirection {
    #[default]
    Horizontal,
    Vertical,
}

const DEFAULT_GAP: f64 = 16.0;

/// Pixels per second, when `speed` is not given.
const DEFAULT_SPEED: f64 = 100.0;

const MS_PER_SECOND: f64 = 1000.0;

const ROOT_CLASS: &str = "overflow-hidden";

/// The animations the track plays, at most one.
type Playing = StoredValue<Option<JsValue>, LocalStorage>;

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

/// Plays `keyframes`, written as JSON, over `duration_ms`, without end and
/// at an even pace. It is `None` when the page refuses them.
fn animate_forever(element: &Element, keyframes: &str, duration_ms: f64) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let options = Object::new();
    let duration = JsValue::from_f64(duration_ms);
    set_property(&options, "duration", &duration);
    let iterations = JsValue::from_f64(f64::INFINITY);
    set_property(&options, "iterations", &iterations);
    let animate = method_of(element, "animate")?;
    animate.call2(element, &keyframes, &options).ok()
}

/// Moves the track at `speed`, from where it stands. A loop lasts one
/// second per pixel, so its rate is the speed in pixels per second; a
/// speed of zero or less holds the track.
fn set_speed(animation: &JsValue, speed: f64) {
    let rate = speed.max(0.0);
    let playback_rate = JsValue::from_f64(rate);
    set_property(animation, "playbackRate", &playback_rate);
}

/// Stops the loop the track plays, if any.
fn stop(playing: Playing) {
    let stopped = playing.try_update_value(Option::take);
    let Some(Some(animation)) = stopped else {
        return;
    };
    let Some(cancel) = method_of(&animation, "cancel") else {
        return;
    };
    let _ = cancel.call0(&animation);
}

fn length_of(size: MeasuredSize, is_horizontal: bool) -> f64 {
    if is_horizontal {
        return size.width;
    }
    size.height
}

/// Where a loop starts: the copy that comes in shows half the track.
fn from_of(content_size: f64, reverse: bool) -> f64 {
    if reverse {
        let half = content_size / 2.0;
        return -half;
    }
    0.0
}

fn to_of(content_size: f64, reverse: bool) -> f64 {
    if reverse {
        return 0.0;
    }
    let half = content_size / 2.0;
    -half
}

fn axis_of(is_horizontal: bool) -> &'static str {
    if is_horizontal {
        return "X";
    }
    "Y"
}

fn flex_direction_of(is_horizontal: bool) -> &'static str {
    if is_horizontal {
        return "row";
    }
    "column"
}

fn keyframes_of(from: f64, to: f64, is_horizontal: bool) -> String {
    let axis = axis_of(is_horizontal);
    format!(
        "[{{\"transform\":\"translate{axis}({from}px)\"}},{{\"transform\":\"translate{axis}({to}px)\"}}]"
    )
}

/// The transform motion writes for an offset: `none` at rest.
fn transform_of(translation: f64, is_horizontal: bool) -> String {
    let is_at_rest = translation == 0.0;
    if is_at_rest {
        return "none".to_string();
    }
    let axis = axis_of(is_horizontal);
    format!("translate{axis}({translation}px)")
}

fn track_style_of(gap: f64, is_horizontal: bool, translation: f64) -> String {
    let flex_direction = flex_direction_of(is_horizontal);
    let transform = transform_of(translation, is_horizontal);
    format!("gap:{gap}px;flex-direction:{flex_direction};transform:{transform}")
}

/// motion's hover leaves touch out.
fn is_touch(event: &PointerEvent) -> bool {
    event.pointer_type() == "touch"
}

/// A track that loops its content without end: the content shows twice in
/// a row and slides by one copy, then starts again, at `speed` pixels per
/// second. With `speed_on_hover`, the track takes that speed under the
/// pointer or the focus, from where it stands. Under reduced motion it
/// stays still.
#[component]
pub fn InfiniteSlider(
    children: ChildrenFn,
    /// The space between two items, in pixels.
    #[prop(default = DEFAULT_GAP)]
    gap: f64,
    /// How fast the track runs, in pixels per second.
    #[prop(default = DEFAULT_SPEED)]
    speed: f64,
    /// How fast the track runs under the pointer or the focus.
    #[prop(optional)]
    speed_on_hover: Option<f64>,
    #[prop(optional)] direction: InfiniteSliderDirection,
    /// Runs the track the other way.
    #[prop(optional)]
    reverse: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let measured = use_measured_size();
    let track = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let current_speed = RwSignal::new(speed);
    let translation = RwSignal::new(0.0_f64);
    let playing: Playing = StoredValue::new_local(None);
    let is_horizontal = direction == InfiniteSliderDirection::Horizontal;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let size = measured.size();
        let element = track.get();
        let reduces_motion = should_reduce_motion.get();
        stop(playing);
        let Some(size) = size else {
            return;
        };
        let Some(element) = element else {
            return;
        };
        let length = length_of(size, is_horizontal);
        let content_size = length + gap;
        let from = from_of(content_size, reverse);
        let to = to_of(content_size, reverse);
        if reduces_motion {
            translation.set(from);
            return;
        }
        let distance = (to - from).abs();
        let duration_ms = distance * MS_PER_SECOND;
        let keyframes = keyframes_of(from, to, is_horizontal);
        let started = animate_forever(&element, &keyframes, duration_ms);
        if let Some(animation) = &started {
            set_speed(animation, current_speed.get_untracked());
        }
        playing.set_value(started);
    });
    Effect::new(move |_| {
        let speed_now = current_speed.get();
        playing.with_value(|animation| {
            if let Some(animation) = animation {
                set_speed(animation, speed_now);
            }
        });
    });
    on_cleanup(move || stop(playing));
    let slow_down = move || {
        if let Some(hover_speed) = speed_on_hover {
            current_speed.set(hover_speed);
        }
    };
    let resume = move || {
        if speed_on_hover.is_some() {
            current_speed.set(speed);
        }
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let track_style = move || track_style_of(gap, is_horizontal, translation.get());

    view! {
        <div class=root_class>
            <div
                class="flex w-max"
                style=track_style
                node_ref=BothNodes(measured.node(), track)
                on:pointerenter=move |event| {
                    if !is_touch(&event) {
                        slow_down();
                    }
                }
                on:pointerleave=move |event| {
                    if !is_touch(&event) {
                        resume();
                    }
                }
                on:focusin=move |_| slow_down()
                on:focusout=move |_| resume()
            >
                {children()}
                {children()}
            </div>
        </div>
    }
}
