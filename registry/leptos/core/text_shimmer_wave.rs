use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{EASE_IN_OUT, KeyframeLoop, LoopTrack, Transition, use_keyframe_loop};
use ndekoui_leptos::use_prefers_reduced_motion;

const ROOT_CLASS: &str = "relative inline-block [perspective:500px]";

const COLOR_CLASS: &str =
    "[--base-color:var(--muted-foreground)] [--base-gradient-color:var(--foreground)]";

const LETTER_CLASS: &str = "inline-block whitespace-pre [transform-style:preserve-3d]";

const BASE_COLOR: &str = "var(--base-color)";

const PEAK_COLOR: &str = "var(--base-gradient-color)";

const RESTING: &str = "translateX(0px) translateY(0px) translateZ(0px) scale(1) rotateY(0deg)";

const LETTER_STYLE: &str = "color:var(--base-color);transform:none";

/// How long the wave rests between two rounds, in seconds per letter.
const REST_PER_LETTER: f64 = 0.05;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// How the wave runs through the letters, and where it takes each one.
#[derive(Clone, PartialEq)]
struct Wave {
    duration: f64,
    spread: f64,
    transition: Transition,
    peak: String,
}

/// The keyframes of one property: its rest, its peak, its rest again. The
/// round holds its last keyframe for the rest between two rounds.
fn track_of(
    wave: &Wave,
    property: &'static str,
    [rest, peak]: [&str; 2],
    index: usize,
    count: usize,
) -> LoopTrack {
    let letter_count = count as f64;
    let moving_ms = wave.transition.milliseconds();
    let resting = letter_count * REST_PER_LETTER / wave.spread;
    let resting_ms = resting * MILLISECONDS_PER_SECOND;
    let duration_ms = moving_ms + resting_ms;
    let moving_percent = moving_ms / duration_ms * 100.0;
    let delay = index as f64 * wave.duration / wave.spread / letter_count;
    let timing = wave.transition.css_timing();
    LoopTrack {
        property,
        values: vec![rest.to_string(), peak.to_string(), rest.to_string()],
        keyframe_easing: Some(timing.easing),
        easing: format!("linear(0, 1 {moving_percent}%, 1)"),
        duration_ms,
        delay_ms: delay * MILLISECONDS_PER_SECOND,
    }
}

/// What the letter at `index` plays. Under reduced motion it stays in place
/// and only its color follows the wave.
fn plan_of(wave: &Wave, index: usize, count: usize, should_reduce_motion: bool) -> KeyframeLoop {
    let color = track_of(wave, "color", [BASE_COLOR, PEAK_COLOR], index, count);
    let mut tracks = vec![color];
    if !should_reduce_motion {
        let transform = track_of(wave, "transform", [RESTING, &wave.peak], index, count);
        tracks.push(transform);
    }
    KeyframeLoop { tracks }
}

/// A text whose letters rise, turn and light up one after the other, in a
/// wave without end. Set `--base-color` and `--base-gradient-color` in
/// `class` to change its colors. Under reduced motion the letters stay in
/// place and only their color follows the wave.
#[component]
pub fn TextShimmerWave(
    /// The text the wave runs through.
    #[prop(into)]
    text: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// How long a letter takes to rise and come back, in seconds.
    #[prop(default = 1.0)]
    duration: f64,
    /// How far a letter comes forward at its peak, in pixels.
    #[prop(default = 10.0)]
    z_distance: f64,
    /// How far a letter moves sideways at its peak, in pixels.
    #[prop(default = 2.0)]
    x_distance: f64,
    /// How far a letter moves down at its peak, in pixels: below 0, it
    /// rises.
    #[prop(default = -2.0)]
    y_distance: f64,
    /// How fast the wave goes from one letter to the next: 2 is twice as
    /// fast.
    #[prop(default = 1.0)]
    spread: f64,
    /// The size of a letter at its peak: 1 keeps its size.
    #[prop(default = 1.1)]
    scale_distance: f64,
    /// How far a letter turns at its peak, in degrees.
    #[prop(default = 10.0)]
    rotate_y_distance: f64,
    /// How a letter moves to its peak and back, instead of `duration` with
    /// an ease in and out.
    #[prop(optional)]
    transition: Option<Transition>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let default_transition = Transition::tween(duration, EASE_IN_OUT);
    let wave = StoredValue::new(Wave {
        duration,
        spread,
        transition: transition.unwrap_or(default_transition),
        peak: format!(
            "translateX({x_distance}px) translateY({y_distance}px) translateZ({z_distance}px) scale({scale_distance}) rotateY({rotate_y_distance}deg)"
        ),
    });
    let letters = move || {
        let characters: Vec<char> = text.with(|text| text.chars().collect());
        let count = characters.len();
        let mut letters = Vec::new();
        for (index, character) in characters.into_iter().enumerate() {
            let plan = Signal::derive(move || {
                let reduce = should_reduce_motion.get();
                wave.with_value(|wave| plan_of(wave, index, count, reduce))
            });
            letters.push(view! { <WaveLetter character=character plan=plan /> });
        }
        letters
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, COLOR_CLASS, &caller_class])
    };

    view! {
        <p class=root_class style="color:var(--base-color)">
            {letters}
        </p>
    }
}

/// One letter of the wave.
#[component]
fn WaveLetter(character: char, plan: Signal<KeyframeLoop>) -> impl IntoView {
    let looped = use_keyframe_loop(plan);

    view! {
        <span node_ref=looped class=LETTER_CLASS style=LETTER_STYLE>
            {character.to_string()}
        </span>
    }
}
