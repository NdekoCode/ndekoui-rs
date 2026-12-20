use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use leptos::web_sys::Element;
use leptos::web_sys::js_sys;
use ndekoui_leptos::cn;

use super::parts::animate::{animate, call_method, cancel_all, elements_in};
use super::parts::use_hover::use_hover;
use super::parts::use_play_while_seen::use_play_while_seen;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::segments::{Segment, Segments};

const DEFAULT_STEP_MS: f64 = 90.0;

const DEFAULT_PAUSE_MS: f64 = 1400.0;

/// One roll of a cube, in milliseconds.
const ROLL_MS: f64 = 520.0;

const ROLL_EASING: &str = "cubic-bezier(0.65, 0, 0.35, 1)";

/// A cube turns round its own middle: half a line behind its face.
const AXIS: &str = "50% 50% -0.5lh";

const PERSPECTIVE: &str = "16em";

const SPACE: char = ' ';

/// The face under the letter, folded down, which the roll brings up.
const BOTTOM_FACE: &str = "transform:rotateX(-90deg);transform-origin:50% 0%";

const ROOT_CLASS: &str = "relative -mx-[0.12em] inline-block overflow-x-clip px-[0.12em]";

/// The time between two starts of a letter's roll: the wave through every
/// letter, the last roll, and the pause.
fn period_of(letter_count: usize, step_ms: f64, pause_ms: f64) -> f64 {
    let steps = letter_count.saturating_sub(1) as f64;
    let wave_ms = steps * step_ms;
    wave_ms + ROLL_MS + pause_ms
}

fn roll_keyframes_of(period: f64) -> String {
    let rest_share = 1.0 - ROLL_MS / period;
    format!(
        "[{{\"offset\":0,\"transform\":\"rotateX(0deg)\"}},{{\"offset\":{rest_share},\"transform\":\"rotateX(0deg)\",\"easing\":\"{ROLL_EASING}\"}},{{\"offset\":1,\"transform\":\"rotateX(90deg)\"}}]"
    )
}

fn position_of(cube: &Element) -> f64 {
    let written = cube.get_attribute("data-position").unwrap_or_default();
    written.parse().unwrap_or_default()
}

fn rolls_of(
    root: &Element,
    letter_count: usize,
    step_ms: f64,
    pause_ms: f64,
    speed: f64,
) -> Vec<JsValue> {
    let period = period_of(letter_count, step_ms, pause_ms);
    let keyframes = roll_keyframes_of(period);
    let mut rolls = Vec::new();
    for cube in elements_in(root, "[data-cube]") {
        let position = position_of(&cube);
        let delay = position * step_ms;
        let options = format!("{{\"duration\":{period},\"delay\":{delay}}}");
        let Some(roll) = animate(&cube, &keyframes, &options, true) else {
            continue;
        };
        let key = JsValue::from_str("playbackRate");
        let rate = JsValue::from_f64(speed);
        let _ = js_sys::Reflect::set(&roll, &key, &rate);
        rolls.push(roll);
    }
    rolls
}

/// A letter as a small cube: the letter on its face and again on the face
/// under it. A space stays flat.
#[component]
fn Cube(letter: char, position: usize) -> impl IntoView {
    let is_space = letter == SPACE;
    if is_space {
        return view! { <span class="inline-block">{letter.to_string()}</span> }.into_any();
    }
    view! {
        <span
            data-cube=""
            data-position=position
            style=format!("transform-origin:{AXIS}")
            class="relative inline-block transform-3d"
        >
            <span class="block backface-hidden">{letter.to_string()}</span>
            <span
                aria-hidden="true"
                style=BOTTOM_FACE
                class="absolute inset-x-0 top-full block select-none backface-hidden"
            >
                {letter.to_string()}
            </span>
        </span>
    }
    .into_any()
}

/// Letters that roll forward like small cubes one after another, a wave
/// that runs through the word and starts again with no seam. It rolls only
/// while someone can see it, and rests under reduced motion.
#[component]
fn RollingLetters(
    text: &'static str,
    /// Milliseconds between the rolls of two letters next to each other.
    #[prop(default = DEFAULT_STEP_MS)]
    step_ms: f64,
    /// Milliseconds the word rests between two waves.
    #[prop(default = DEFAULT_PAUSE_MS)]
    pause_ms: f64,
    /// How fast the wave plays, 1 at its own pace.
    #[prop(into, default = Signal::stored(1.0))]
    speed: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let seen = use_play_while_seen::<Span>();
    let node_ref = seen.node_ref;
    let is_playing = seen.is_playing;
    let rolls = StoredValue::new_local(Vec::<JsValue>::new());
    let letter_count = text.chars().count();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let playing = is_playing.get();
        let stopped = rolls.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        cancel_all(&stopped);
        let Some(root) = node_ref.get() else {
            return;
        };
        if !playing {
            return;
        }
        let latest_speed = speed.get_untracked();
        let started = rolls_of(&root, letter_count, step_ms, pause_ms, latest_speed);
        rolls.set_value(started);
    });
    Effect::new(move |_| {
        let rate = speed.get();
        let rate = JsValue::from_f64(rate);
        rolls.with_value(|rolls| {
            for roll in rolls {
                call_method(roll, "updatePlaybackRate", &rate);
            }
        });
    });
    on_cleanup(move || {
        let stopped = rolls.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        cancel_all(&stopped);
    });
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let cubes = text
        .chars()
        .enumerate()
        .map(|(position, letter)| view! { <Cube letter=letter position=position /> })
        .collect_view();
    view! {
        <span node_ref=node_ref class=root_class>
            <span class="sr-only">{text}</span>
            <span
                aria-hidden="true"
                style=format!("perspective:{PERSPECTIVE}")
                class="inline-flex whitespace-pre"
            >
                {cubes}
            </span>
        </span>
    }
}

/// The pace of the wave.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pace {
    Calm,
    Quick,
}

fn speed_of(pace: Pace) -> f64 {
    match pace {
        Pace::Calm => 1.0,
        Pace::Quick => 2.4,
    }
}

fn value_of(pace: Pace) -> String {
    match pace {
        Pace::Calm => "calm".to_string(),
        Pace::Quick => "quick".to_string(),
    }
}

fn pace_of(value: &str) -> Pace {
    if value == "quick" {
        return Pace::Quick;
    }
    Pace::Calm
}

fn paces() -> Vec<Segment> {
    vec![Segment::new("calm", "Calm"), Segment::new("quick", "Quick")]
}

const CALM_SHOWN_MS: f64 = 9000.0;

const QUICK_SHOWN_MS: f64 = 6000.0;

/// A word whose letters roll like cubes, with a control for the pace of
/// the wave. It shows both paces in turn while nobody takes over.
#[component]
pub fn TextEffect06() -> impl IntoView {
    let pace = RwSignal::new(Pace::Calm);
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps = vec![
        AutoplayStep::new(CALM_SHOWN_MS, move || pace.set(Pace::Quick)),
        AutoplayStep::new(QUICK_SHOWN_MS, move || pace.set(Pace::Calm)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(0.0)
        .on_reset(move || pace.set(Pace::Calm))
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let value = Signal::derive(move || value_of(pace.get()));
    let speed = Signal::derive(move || speed_of(pace.get()));
    let change_pace = Callback::new(move |value: String| pace.set(pace_of(&value)));
    view! {
        <div
            node_ref=autoplay.node_ref
            class="@container flex w-full max-w-[34rem] flex-col items-center gap-5"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <p class="text-[length:clamp(2.25rem,14cqw,4rem)] leading-[1.1] font-semibold">
                <RollingLetters text="Launch day" speed=speed />
            </p>
            <Segments
                value=value
                segments=paces()
                on_value_change=change_pace
                label="Wave pace"
            />
        </div>
    }
}
