//! The strokes a thinking mark lands on when the work is done.

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::Object;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

use super::loops::{play_keyframes, set_value};

const EASE_OUT_STRONG_CSS: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// From nothing drawn to the whole stroke, on a path of length 1.
const DRAW_KEYFRAMES: &str = r#"[{"strokeDasharray":"0 1"},{"strokeDasharray":"1 1"}]"#;

const FADE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.1, CubicBezier::new(0.0, 0.0, 0.58, 1.0));

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

fn layer_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let initial = layer_start_of(should_reduce_motion);
    PresenceMotion {
        initial,
        animate: SHOWN,
        exit: HIDDEN,
        transition: FADE_IN,
        delay: 0.0,
        exit_transition: LEAVE,
        exit_delay: 0.0,
    }
}

fn layer_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return HIDDEN;
    }
    SHOWN
}

/// The strokes a mark lands on when the work is done, over the whole mark,
/// in the text colour of success. It leaves faster than it came, and under
/// reduced motion it fades in already drawn.
#[component]
pub fn DoneLayer(
    /// The work is done: the layer comes in, and leaves when it starts again.
    #[prop(into)]
    is_shown: Signal<bool>,
    /// Inside a 24 by 24 box.
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || layer_motion_of(should_reduce_motion.get()));
    let presence = use_presence(is_shown, motion);
    let children = StoredValue::new(children);
    view! {
        <Show when=move || presence.is_mounted()>
            <svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="text-success-foreground absolute inset-0 size-full"
                style=move || presence.style()
                node_ref=presence.node()
            >
                {children.with_value(|children| children())}
            </svg>
        </Show>
    }
}

/// Draws the stroke from its start over `duration_s` seconds, after
/// `delay_s`.
fn draw(element: &Element, duration_s: f64, delay_s: f64) {
    let options = Object::new();
    let duration_ms = duration_s * MILLISECONDS_PER_SECOND;
    let duration = JsValue::from_f64(duration_ms);
    set_value(&options, "duration", &duration);
    let delay_ms = delay_s * MILLISECONDS_PER_SECOND;
    let delay = JsValue::from_f64(delay_ms);
    set_value(&options, "delay", &delay);
    let easing = JsValue::from_str(EASE_OUT_STRONG_CSS);
    set_value(&options, "easing", &easing);
    let fill = JsValue::from_str("backwards");
    set_value(&options, "fill", &fill);
    let _ = play_keyframes(element, DRAW_KEYFRAMES, &options);
}

/// A stroke that draws itself from its start, after `delay_s` seconds;
/// already drawn under reduced motion. Give the stroke `pathLength="1"`,
/// `stroke-dashoffset="0"` and `stroke-dasharray="1 1"`, and this node.
pub fn use_drawn_stroke<E>(duration_s: f64, delay_s: f64) -> NodeRef<E>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let node_ref = NodeRef::<E>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(stroke) = node_ref.get() else {
            return;
        };
        let is_still = should_reduce_motion.get_untracked();
        if is_still {
            return;
        }
        let element: Element = stroke.unchecked_into();
        draw(&element, duration_s, delay_s);
    });
    node_ref
}
