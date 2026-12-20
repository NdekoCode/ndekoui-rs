use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::animate::use_scene;
use self::parts::use_hover::use_hover;
use self::parts::use_play_while_seen::use_play_while_seen;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::segments::{Segment, Segments};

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

/// Rolls each cube of the root forever, each a step after the one before,
/// and takes the speed of the wave as a message.
const ROLL_BODY: &str = r#"(root) => {
const stepMs = __STEP_MS__;
const period = __PERIOD__;
const keyframes = __KEYFRAMES__;
const cubes = Array.from(root.querySelectorAll("[data-cube]"));
const rolls = cubes.map((cube) => {
  const position = Number(cube.dataset.position);
  const delay = position * stepMs;
  return cube.animate(keyframes, { duration: period, delay, iterations: Infinity });
});
return {
  stop() {
    for (const roll of rolls) {
      roll.cancel();
    }
  },
  receive(speed) {
    for (const roll of rolls) {
      roll.updatePlaybackRate(speed);
    }
  },
};
}"#;

fn body_of(is_playing: bool, letter_count: usize, step_ms: f64, pause_ms: f64) -> Option<String> {
    if !is_playing {
        return None;
    }
    let period = period_of(letter_count, step_ms, pause_ms);
    let keyframes = roll_keyframes_of(period);
    let step = step_ms.to_string();
    let body = ROLL_BODY.replace("__STEP_MS__", &step);
    let period = period.to_string();
    let body = body.replace("__PERIOD__", &period);
    let body = body.replace("__KEYFRAMES__", &keyframes);
    Some(body)
}

/// A letter as a small cube: the letter on its face and again on the face
/// under it. A space stays flat.
#[component]
fn Cube(letter: char, position: usize) -> Element {
    let is_space = letter == SPACE;
    if is_space {
        return rsx! {
            span { class: "inline-block", "{letter}" }
        };
    }
    rsx! {
        span {
            "data-cube": "",
            "data-position": "{position}",
            style: "transform-origin:{AXIS}",
            class: "relative inline-block transform-3d",
            span { class: "block backface-hidden", "{letter}" }
            span {
                aria_hidden: "true",
                style: BOTTOM_FACE,
                class: "absolute inset-x-0 top-full block select-none backface-hidden",
                "{letter}"
            }
        }
    }
}

/// Letters that roll forward like small cubes one after another, a wave
/// that runs through the word and starts again with no seam. It rolls only
/// while someone can see it, and rests under reduced motion.
#[component]
fn RollingLetters(
    text: &'static str,
    /// Milliseconds between the rolls of two letters next to each other.
    #[props(default = DEFAULT_STEP_MS)]
    step_ms: f64,
    /// Milliseconds the word rests between two waves.
    #[props(default = DEFAULT_PAUSE_MS)]
    pause_ms: f64,
    /// How fast the wave plays, 1 at its own pace.
    #[props(default = 1.0)]
    speed: f64,
    #[props(into)] class: Option<String>,
) -> Element {
    let seen = use_play_while_seen();
    let letter_count = text.chars().count();
    let body = body_of(seen.is_playing, letter_count, step_ms, pause_ms);
    let scene = use_scene(body.clone());
    // The rolls a script starts take the speed as a message, so each new
    // script, after a pause too, gets the speed once it runs.
    let mut sent = use_hook(|| CopyValue::new(None::<(String, f64)>));
    let wanted = body.map(|body| (body, speed));
    let has_sent = *sent.peek() == wanted;
    let is_running = scene.has_mounted();
    let should_send = !has_sent && is_running;
    if should_send {
        if wanted.is_some() {
            scene.send(speed);
        }
        sent.set(wanted);
    }
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);
    rsx! {
        span {
            class: root_class,
            "data-ndekoui-seen": seen.mark(),
            "data-ndekoui-text-scene": scene.mark(),
            onmounted: move |event: MountedEvent| {
                seen.on_mounted(event.clone());
                scene.on_mounted(event);
            },
            span { class: "sr-only", "{text}" }
            span {
                aria_hidden: "true",
                style: "perspective:{PERSPECTIVE}",
                class: "inline-flex whitespace-pre",
                for (position, letter) in text.chars().enumerate() {
                    Cube { key: "{position}", letter, position }
                }
            }
        }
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
pub fn TextEffect06() -> Element {
    let mut pace = use_signal(|| Pace::Calm);
    let hover = use_hover();
    let steps = vec![
        AutoplayStep::new(CALM_SHOWN_MS, move || pace.set(Pace::Quick)),
        AutoplayStep::new(QUICK_SHOWN_MS, move || pace.set(Pace::Calm)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(0.0)
        .on_reset(move || pace.set(Pace::Calm))
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    let current = pace();
    rsx! {
        div {
            class: "@container flex w-full max-w-[34rem] flex-col items-center gap-5",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            p { class: "text-[length:clamp(2.25rem,14cqw,4rem)] leading-[1.1] font-semibold",
                RollingLetters { text: "Launch day", speed: speed_of(current) }
            }
            Segments {
                value: value_of(current),
                segments: paces(),
                on_value_change: move |value: String| pace.set(pace_of(&value)),
                label: "Wave pace",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
