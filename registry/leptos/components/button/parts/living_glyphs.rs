use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::icons::{ArrowRightIcon, BellIcon};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::use_pose::Pose;

/// The icons that answer the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivingIconName {
    Arrow,
    Download,
    Bin,
    Bell,
}

/// One-shot keyframes and their options, written as JSON.
struct Act {
    keyframes: String,
    options: &'static str,
}

/// What a glyph plays when it is reached and when it is pressed.
struct Acts {
    hover: Act,
    press: Act,
}

const SWING_OFFSETS: [f64; 6] = [0.0, 0.16, 0.42, 0.64, 0.82, 1.0];

const SWING_REACH: [f64; 6] = [0.0, 1.0, -0.75, 0.45, -0.2, 0.0];

/// The bell hangs from its top, a little below the top of its box.
const BELL_HINGE: &str = "transform-origin:50% 8%";

/// The lid turns about its left end, which is where the bin's hinge would
/// be.
const LID_HINGE: &str = "transform-origin:4px 7.5px";

const POSE_MOTION: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

/// The arrow leaves through the right edge of its slot and comes back from
/// the left edge, with a short beat of an empty slot between.
const ARROW_ROLL: &str = r#"[{"offset":0,"transform":"translateX(0%)","opacity":1,"easing":"cubic-bezier(0.77, 0, 0.175, 1)"},{"offset":0.4,"transform":"translateX(130%)","opacity":0},{"offset":0.46,"transform":"translateX(-130%)","opacity":0,"easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"offset":1,"transform":"translateX(0%)","opacity":1}]"#;

const ARROW_POKE: &str = r#"[{"offset":0,"transform":"translateX(0px)"},{"offset":0.4,"transform":"translateX(2.5px)"},{"offset":1,"transform":"translateX(0px)"}]"#;

const ARROW_ROLL_OPTIONS: &str = r#"{"duration":560}"#;

const ARROW_POKE_OPTIONS: &str = r#"{"duration":280,"easing":"cubic-bezier(0.23, 1, 0.32, 1)"}"#;

const BELL_HOVER_OPTIONS: &str = r#"{"duration":800}"#;

const BELL_PRESS_OPTIONS: &str = r#"{"duration":520}"#;

fn swing_frame_of(offset: f64, reach: f64, amplitude: f64) -> String {
    let angle = amplitude * reach;
    format!(r#"{{"offset":{offset},"transform":"rotate({angle}deg)","easing":"ease-in-out"}}"#)
}

fn swing_keyframes_of(amplitude: f64) -> String {
    let frames: Vec<String> = SWING_OFFSETS
        .iter()
        .zip(SWING_REACH)
        .map(|(offset, reach)| swing_frame_of(*offset, reach, amplitude))
        .collect();
    let joined = frames.join(",");
    format!("[{joined}]")
}

fn arrow_acts() -> Acts {
    let hover = Act {
        keyframes: ARROW_ROLL.to_string(),
        options: ARROW_ROLL_OPTIONS,
    };
    let press = Act {
        keyframes: ARROW_POKE.to_string(),
        options: ARROW_POKE_OPTIONS,
    };
    Acts { hover, press }
}

fn bell_acts() -> Acts {
    let hover = Act {
        keyframes: swing_keyframes_of(14.0),
        options: BELL_HOVER_OPTIONS,
    };
    let press = Act {
        keyframes: swing_keyframes_of(20.0),
        options: BELL_PRESS_OPTIONS,
    };
    Acts { hover, press }
}

fn arrow_drop_of(pose: Pose) -> &'static str {
    match pose {
        Pose::Rest => "transform:translateY(0px)",
        Pose::Hover => "transform:translateY(2.4px)",
        Pose::Press => "transform:translateY(3.6px)",
    }
}

fn lid_turn_of(pose: Pose) -> &'static str {
    match pose {
        Pose::Rest => "transform:translateY(0px) rotate(0deg)",
        Pose::Hover => "transform:translateY(-1.5px) rotate(-12deg)",
        Pose::Press => "transform:translateY(0.9px) rotate(0deg)",
    }
}

/// `element.animate(keyframes, options)` once, when the engine has it.
fn play(element: &Element, act: &Act) {
    let Ok(keyframes) = JSON::parse(&act.keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(act.options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(method) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(animate) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(element, &keyframes, &options);
}

/// The act a change of pose plays, if any: the press act on any press, the
/// hover act when the control is reached from rest.
fn act_of(previous: Pose, pose: Pose, acts: &Acts) -> Option<&Act> {
    if pose == Pose::Press {
        return Some(&acts.press);
    }
    let is_hover = pose == Pose::Hover;
    let was_rest = previous == Pose::Rest;
    let starts_hover = is_hover && was_rest;
    if starts_hover {
        return Some(&acts.hover);
    }
    None
}

/// Plays an act on the element it returns when the pose changes. Nothing
/// plays under reduced motion.
fn use_acts(pose: Signal<Pose>, acts_of: fn() -> Acts) -> NodeRef<Span> {
    let node = NodeRef::<Span>::new();
    let is_still = use_prefers_reduced_motion();
    let acts = acts_of();
    // Effects run after mount, and never on the server.
    Effect::new(move |before: Option<Pose>| {
        let now = pose.get();
        let previous = before.unwrap_or(Pose::Rest);
        let Some(target) = node.get_untracked() else {
            return now;
        };
        let has_changed = previous != now;
        if !has_changed {
            return now;
        }
        if is_still.get_untracked() {
            return now;
        }
        let Some(act) = act_of(previous, now, &acts) else {
            return now;
        };
        let element: Element = target.unchecked_into();
        play(&element, act);
        now
    });
    node
}

#[component]
fn ArrowGlyph(pose: Signal<Pose>) -> impl IntoView {
    let node = use_acts(pose, arrow_acts);
    view! {
        <span
            aria-hidden="true"
            class="flex size-4 shrink-0 items-center justify-center overflow-hidden"
        >
            <span node_ref=node class="flex">
                <ArrowRightIcon />
            </span>
        </span>
    }
}

#[component]
fn BellGlyph(pose: Signal<Pose>) -> impl IntoView {
    let node = use_acts(pose, bell_acts);
    view! {
        <span node_ref=node aria-hidden="true" style=BELL_HINGE class="flex shrink-0">
            <BellIcon />
        </span>
    }
}

/// The module's tray and arrow cannot move apart, so this one draws them
/// as two parts on the same grid and stroke.
#[component]
fn DownloadGlyph(pose: Signal<Pose>) -> impl IntoView {
    let drop = move || arrow_drop_of(pose.get());
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class="size-4"
        >
            <g style=drop class=POSE_MOTION>
                <path d="M12 3.5v11" />
                <path d="m7.5 10 4.5 4.5 4.5-4.5" />
            </g>
            <path d="M4.5 15.5v2.2a2.3 2.3 0 0 0 2.3 2.3h10.4a2.3 2.3 0 0 0 2.3-2.3v-2.2" />
        </svg>
    }
}

/// The module's bin draws its lid and its body as one shape, so the lid
/// cannot lift; this one draws them apart.
#[component]
fn BinGlyph(pose: Signal<Pose>) -> impl IntoView {
    let lid = move || {
        let turn = lid_turn_of(pose.get());
        format!("{turn};{LID_HINGE}")
    };
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class="size-4"
        >
            <g style=lid class=POSE_MOTION>
                <path d="M4 7.5h16" />
                <path d="M9.5 7.5V6.1A1.1 1.1 0 0 1 10.6 5h2.8a1.1 1.1 0 0 1 1.1 1.1v1.4" />
            </g>
            <path d="M6 7.5l.85 11.1a2 2 0 0 0 2 1.9h6.3a2 2 0 0 0 2-1.9L18 7.5" />
            <path d="M10.2 11.5v5M13.8 11.5v5" />
        </svg>
    }
}

/// The icon of `icon` in `pose`: the arrow leaves and returns, the bin
/// lifts its lid, the bell swings once, the download drops.
#[component]
pub fn LivingGlyph(icon: LivingIconName, pose: Signal<Pose>) -> impl IntoView {
    match icon {
        LivingIconName::Arrow => view! { <ArrowGlyph pose=pose /> }.into_any(),
        LivingIconName::Download => view! { <DownloadGlyph pose=pose /> }.into_any(),
        LivingIconName::Bin => view! { <BinGlyph pose=pose /> }.into_any(),
        LivingIconName::Bell => view! { <BellGlyph pose=pose /> }.into_any(),
    }
}
