use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{Timer, start_timeout};

use self::parts::animate::animate_child;
use self::parts::use_hover::use_hover;
use self::parts::use_play_while_seen::use_play_while_seen;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::segments::{Segment, Segments};

/// Which way the phrase that leaves turns: `Up` tips its top edge away,
/// `Down` its bottom edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SwapDirection {
    #[default]
    Up,
    Down,
}

const DEFAULT_HOLD_MS: u64 = 2600;

const TURN_MS: f64 = 640.0;

const TURN_EASING: &str = "cubic-bezier(0.77, 0, 0.175, 1)";

/// The two phrases are faces of one drum: they turn round an axis this far
/// behind the line, so they stay a quarter turn apart.
const AXIS: &str = "50% 50% -0.6em";

const PERSPECTIVE: &str = "30em";

const SHARP: &str = "blur(0px)";

const BLURRED: &str = "blur(2px)";

/// The leaving phrase is gone by this share of the turn and the arriving
/// one starts to show after the matching share, so the two never read as
/// one smear.
const LEAVES_BY: f64 = 0.6;

const ARRIVES_FROM: f64 = 0.4;

const SWAP_CLASS: &str =
    "relative -mx-[0.1em] inline-grid max-w-full overflow-x-clip px-[0.1em] text-start";

const FACE_CLASS: &str = "col-start-1 row-start-1 data-[current=false]:pointer-events-none data-[current=false]:opacity-0 data-[current=false]:select-none";

fn next_index_of(current: usize, count: usize) -> usize {
    let next = current + 1;
    next % count
}

fn away_of(direction: SwapDirection) -> &'static str {
    match direction {
        SwapDirection::Up => "rotateX(90deg)",
        SwapDirection::Down => "rotateX(-90deg)",
    }
}

fn toward_of(direction: SwapDirection) -> &'static str {
    match direction {
        SwapDirection::Up => "rotateX(-90deg)",
        SwapDirection::Down => "rotateX(90deg)",
    }
}

fn leave_keyframes_of(direction: SwapDirection) -> String {
    let away = away_of(direction);
    format!(
        "[{{\"transform\":\"rotateX(0deg)\",\"opacity\":1,\"filter\":\"{SHARP}\"}},{{\"offset\":{LEAVES_BY},\"opacity\":0}},{{\"transform\":\"{away}\",\"opacity\":0,\"filter\":\"{BLURRED}\"}}]"
    )
}

fn arrive_keyframes_of(direction: SwapDirection) -> String {
    let toward = toward_of(direction);
    format!(
        "[{{\"transform\":\"{toward}\",\"opacity\":0,\"filter\":\"{BLURRED}\"}},{{\"offset\":{ARRIVES_FROM},\"opacity\":0}},{{\"transform\":\"rotateX(0deg)\",\"opacity\":1,\"filter\":\"{SHARP}\"}}]"
    )
}

fn timing() -> String {
    format!("{{\"duration\":{TURN_MS},\"easing\":\"{TURN_EASING}\"}}")
}

/// Turns the face at `previous` away and the face at `shown` in. The
/// faces follow the line a screen reader reads, so face `n` is child
/// `n + 1`.
fn turn(selector: &str, previous: usize, shown: usize, direction: SwapDirection) {
    let timing = timing();
    let leave = leave_keyframes_of(direction);
    animate_child(selector, previous + 1, &leave, &timing);
    let arrive = arrive_keyframes_of(direction);
    animate_child(selector, shown + 1, &arrive, &timing);
}

/// The index the rest timer runs for: none while the headline holds.
fn turn_key_of(is_turning: bool, index: usize) -> Option<usize> {
    if !is_turning {
        return None;
    }
    Some(index)
}

/// A headline that alternates between phrases. Each one turns away round
/// an axis behind the line while the next turns in from the other side, in
/// soft perspective. The phrases share one box, so the headline keeps the
/// size of the longest and nothing under it moves. It holds under the
/// pointer, off screen and in a hidden tab, and under reduced motion it
/// rests on the first phrase.
#[component]
fn PerspectiveSwap(
    /// The phrases the headline goes through, two or three of them.
    phrases: &'static [&'static str],
    #[props(default)] direction: SwapDirection,
    /// How long a phrase rests before the next one turns in, in
    /// milliseconds.
    #[props(default = DEFAULT_HOLD_MS)]
    hold_ms: u64,
    /// What a screen reader reads in place of the phrases.
    label: Option<&'static str>,
    #[props(into)] class: Option<String>,
) -> Element {
    let seen = use_play_while_seen();
    let hover = use_hover();
    let mut index = use_signal(|| 0_usize);
    let mut turn_key = use_hook(|| CopyValue::new(None::<usize>));
    let mut timer = use_hook(|| CopyValue::new(None::<Timer>));
    let mut last_shown = use_hook(|| CopyValue::new(0_usize));
    let count = phrases.len();
    let has_several = count > 1;
    let can_turn = seen.is_playing && has_several;
    let is_turning = can_turn && !hover.is_hovered();
    let current = index();
    let shown = current % count.max(1);
    let key = turn_key_of(is_turning, current);
    let has_new_key = *turn_key.peek() != key;
    if has_new_key {
        let stopped = timer.write().take();
        if let Some(stopped) = stopped {
            stopped.clear();
        }
        turn_key.set(key);
        if key.is_some() {
            let next = move || index.set(next_index_of(current, count));
            let started = start_timeout(next, hold_ms);
            timer.set(Some(started));
        }
    }
    let previous = *last_shown.peek();
    let has_turned = previous != shown;
    if has_turned {
        last_shown.set(shown);
        let has_mounted = seen.mark().is_some();
        let can_animate = has_mounted && !seen.is_still;
        if can_animate {
            let selector = seen.selector();
            turn(&selector, previous, shown, direction);
        }
    }
    if count == 0 {
        return rsx! {};
    }
    let joined = phrases.join(", ");
    let spoken = label.map_or(joined, str::to_string);
    let caller_class = class.unwrap_or_default();
    let swap_class = cn(&[SWAP_CLASS, &caller_class]);
    rsx! {
        span {
            style: "perspective:{PERSPECTIVE}",
            class: swap_class,
            "data-ndekoui-seen": seen.mark(),
            onmounted: move |event| seen.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            span { class: "sr-only", "{spoken}" }
            for (position, phrase) in phrases.iter().enumerate() {
                span {
                    key: "{position}",
                    aria_hidden: "true",
                    "data-current": (position == shown).to_string(),
                    style: "transform-origin:{AXIS}",
                    class: FACE_CLASS,
                    "{phrase}"
                }
            }
        }
    }
}

const PHRASES: [&str; 3] = [
    "Plan the week together",
    "Ship before Friday",
    "Review on Monday",
];

/// About three turns each way, so both directions are seen before the
/// demonstration goes round again.
const UP_SHOWN_MS: f64 = 10000.0;

const DOWN_SHOWN_MS: f64 = 10000.0;

fn value_of(direction: SwapDirection) -> String {
    match direction {
        SwapDirection::Up => "up".to_string(),
        SwapDirection::Down => "down".to_string(),
    }
}

fn direction_of(value: &str) -> SwapDirection {
    if value == "down" {
        return SwapDirection::Down;
    }
    SwapDirection::Up
}

fn directions() -> Vec<Segment> {
    vec![Segment::new("up", "Up"), Segment::new("down", "Down")]
}

/// A headline that turns between three phrases, with a control for the
/// way they turn. It shows both ways in turn while nobody takes over.
#[component]
pub fn TextEffect05() -> Element {
    let mut direction = use_signal(|| SwapDirection::Up);
    let hover = use_hover();
    let steps = vec![
        AutoplayStep::new(UP_SHOWN_MS, move || direction.set(SwapDirection::Down)),
        AutoplayStep::new(DOWN_SHOWN_MS, move || direction.set(SwapDirection::Up)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(0.0)
        .on_reset(move || direction.set(SwapDirection::Up))
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    let turn_direction = direction();
    rsx! {
        div {
            class: "@container flex w-full max-w-[34rem] flex-col gap-5",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            p { class: "text-2xl leading-tight font-semibold text-balance @md:text-3xl",
                PerspectiveSwap { phrases: &PHRASES, direction: turn_direction }
            }
            Segments {
                value: value_of(turn_direction),
                segments: directions(),
                on_value_change: move |value: String| direction.set(direction_of(&value)),
                label: "Turn direction",
                class: "self-start",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
