use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Object, Reflect};
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

const SWEEP_MS: f64 = 1100.0;

const SWEEP: &str = r#"[{"transform":"translateX(-100%)"},{"transform":"translateX(200%)"}]"#;

const SETTLE_MS: f64 = 280.0;

const SETTLE: &str =
    r#"[{"opacity":0,"transform":"scale(1.04)"},{"opacity":1,"transform":"scale(1)"}]"#;

const FADE_MS: f64 = 200.0;

const FADE: &str = r#"[{"opacity":0},{"opacity":1}]"#;

/// motion's `EASE_OUT_STRONG`, as the browser writes it.
const EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const BAR: &str = "bg-foreground/[0.07] relative block h-3 overflow-hidden rounded-full";

const BAND: &str = "via-foreground/10 absolute inset-y-0 start-0 w-1/2 bg-linear-to-r from-transparent to-transparent";

type Running = StoredValue<Option<JsValue>, LocalStorage>;

fn set_option(options: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(options, &key, value);
}

/// `element.animate(keyframes, options)`, the keyframes written as JSON. It
/// is `None` where the browser has no animations or refuses them.
fn animate(element: &Element, keyframes: &str, options: &Object) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let key = JsValue::from_str("animate");
    let method = Reflect::get(element, &key).ok()?;
    let method = method.dyn_into::<Function>().ok()?;
    method.call2(element, &keyframes, options).ok()
}

fn cancel(animation: &JsValue) {
    let key = JsValue::from_str("cancel");
    let Ok(method) = Reflect::get(animation, &key) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call0(animation);
}

/// The band crosses its bar forever, at an even pace.
fn sweep(element: &Element) -> Option<JsValue> {
    let options = Object::new();
    let duration = JsValue::from_f64(SWEEP_MS);
    set_option(&options, "duration", &duration);
    let iterations = JsValue::from_f64(f64::INFINITY);
    set_option(&options, "iterations", &iterations);
    let easing = JsValue::from_str("linear");
    set_option(&options, "easing", &easing);
    animate(element, SWEEP, &options)
}

fn stop(running: Running) {
    let stopped = running.try_update_value(Option::take);
    let Some(Some(animation)) = stopped else {
        return;
    };
    cancel(&animation);
}

fn sweeps_of(is_active: bool, should_reduce_motion: bool) -> bool {
    if should_reduce_motion {
        return false;
    }
    is_active
}

/// A bar where a value is being fetched, crossed by a light band. Off
/// screen, or under reduced motion, the band stays still.
#[component]
pub fn ShimmerBar(#[prop(into)] is_active: Signal<bool>, class: &'static str) -> impl IntoView {
    let band = NodeRef::<Span>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let running: Running = StoredValue::new_local(None);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let element = band.get();
        let active = is_active.get();
        let reduces = should_reduce_motion.get();
        stop(running);
        let sweeps = sweeps_of(active, reduces);
        if !sweeps {
            return;
        }
        let Some(element) = element else {
            return;
        };
        let started = sweep(&element);
        running.set_value(started);
    });
    on_cleanup(move || stop(running));
    let classes = cn(&[BAR, class]);
    view! {
        <span aria-hidden="true" class=classes>
            <span node_ref=band class=BAND></span>
        </span>
    }
}

fn land_keyframes_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return FADE;
    }
    SETTLE
}

fn land_ms_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return FADE_MS;
    }
    SETTLE_MS
}

/// The value settles from a little larger and faded, once.
fn land(element: &Element, should_reduce_motion: bool) {
    let options = Object::new();
    let land_ms = land_ms_of(should_reduce_motion);
    let duration = JsValue::from_f64(land_ms);
    set_option(&options, "duration", &duration);
    let easing = JsValue::from_str(EASING);
    set_option(&options, "easing", &easing);
    let keyframes = land_keyframes_of(should_reduce_motion);
    let _ = animate(element, keyframes, &options);
}

/// A value the agent found. The one that has just arrived settles in as it
/// mounts; a value that was there already is simply drawn, as motion reads
/// `initial` only once.
#[component]
pub fn LandedValue(is_landing: bool, children: Children) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        if !is_landing {
            return;
        }
        let reduces = should_reduce_motion.get_untracked();
        land(&element, reduces);
    });
    view! {
        <span node_ref=node class="inline-block origin-left">
            {children()}
        </span>
    }
}
