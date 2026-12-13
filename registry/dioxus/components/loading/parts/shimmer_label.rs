//! The words of a thinking status, with a light that passes over them.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::words::{leading_space_of, words_of};

use super::loops::{Frame, LoopSpec, keyframes_json};
use super::use_loops::use_loops;

const LETTER_STEP_MS: f64 = 70.0;

const GLINT_RISE_MS: f64 = 140.0;

const GLINT_FALL_MS: f64 = 260.0;

/// How far the light lifts a letter towards the text colour: a soft
/// shimmer, short of a flash.
const GLINT_PEAK: f64 = 0.85;

const PASS_REST_MS: f64 = 900.0;

const SINE_EASING: &str = "cubic-bezier(0.37, 0, 0.63, 1)";

const GLINT: &str = "[data-glint]";

const LABEL: &str = "relative block min-w-0 transition-colors duration-200";

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const RISE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    RISE
}

fn letter_count_of(text: &str) -> usize {
    let words = words_of(text);
    words.iter().map(|word| word.chars().count()).sum()
}

fn period_of(letter_count: usize) -> f64 {
    let sweep = letter_count as f64 * LETTER_STEP_MS;
    let glint = GLINT_RISE_MS + GLINT_FALL_MS;
    sweep + glint + PASS_REST_MS
}

fn glint_keyframes_of(period_ms: f64) -> String {
    let lit_at = GLINT_RISE_MS / period_ms;
    let gone_at = (GLINT_RISE_MS + GLINT_FALL_MS) / period_ms;
    let frames = [
        Frame {
            opacity: Some(0.0),
            offset: 0.0,
            easing: Some(SINE_EASING),
            ..Frame::default()
        },
        Frame {
            opacity: Some(GLINT_PEAK),
            offset: lit_at,
            easing: Some(SINE_EASING),
            ..Frame::default()
        },
        Frame {
            opacity: Some(0.0),
            offset: gone_at,
            ..Frame::default()
        },
        Frame {
            opacity: Some(0.0),
            offset: 1.0,
            ..Frame::default()
        },
    ];
    keyframes_json(&frames)
}

/// A soft light passes over the letters one after the other: each one
/// brightens towards the text colour and fades back.
fn glint_specs_of(text: &str) -> Vec<LoopSpec> {
    let letter_count = letter_count_of(text);
    let period_ms = period_of(letter_count);
    let keyframes = glint_keyframes_of(period_ms);
    let mut specs = Vec::new();
    for index in 0..letter_count {
        let delay_ms = index as f64 * LETTER_STEP_MS;
        let spec = LoopSpec {
            selector: GLINT,
            index,
            keyframes: keyframes.clone(),
            fallback: None,
            duration_ms: period_ms,
            delay_ms,
        };
        specs.push(spec);
    }
    specs
}

fn tone_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-foreground";
    }
    "text-muted-foreground"
}

/// A word never breaks inside itself; each letter carries its own light
/// over it.
#[component]
fn Word(word: String) -> Element {
    let letters: Vec<String> = word.chars().map(String::from).collect();
    rsx! {
        span { class: "whitespace-nowrap",
            for (index, letter) in letters.into_iter().enumerate() {
                span { key: "{index}", class: "relative inline-block",
                    "{letter}"
                    span {
                        "data-glint": "",
                        class: "text-foreground pointer-events-none absolute inset-0 opacity-0 select-none",
                        "{letter}"
                    }
                }
            }
        }
    }
}

/// One label's words, with the loops of their light.
#[component]
fn ShimmerText(text: String, can_loop: bool) -> Element {
    let looped = use_loops(can_loop, || glint_specs_of(&text));
    let words = words_of(&text);
    rsx! {
        span {
            class: "block",
            "data-ndekoui-loops": looped.mark(),
            onmounted: move |event| looped.on_mounted(event),
            for (index, word) in words.into_iter().enumerate() {
                Fragment { key: "{index}",
                    {leading_space_of(index)}
                    Word { word }
                }
            }
        }
    }
}

/// One label, rising in, at rest or leaving.
#[component]
fn ShimmerRow(
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    can_loop: bool,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ShimmerText { text, can_loop }
        }
    }
}

/// The words of a status, muted while the work runs, with a light that
/// passes over them letter by letter (opacity only), and in the text colour
/// once it is done. A new label rises in as the old one leaves. The words
/// are drawn for the eye: the status that holds them says them once.
#[component]
pub fn ShimmerLabel(text: String, is_done: bool, can_loop: bool, class: &'static str) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = presence_of(should_reduce_motion());
    let list = use_swap(&text, String::clone);
    let rows = list.rows();
    let classes = cn(&[LABEL, tone_of(is_done), class]);
    rsx! {
        span { "aria-hidden": "true", class: classes,
            for row in rows {
                ShimmerRow {
                    key: "{row.key}",
                    text: row.item,
                    presence: row.presence,
                    motion,
                    can_loop,
                }
            }
        }
    }
}
