use leptos::html::{Div, Span};
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;

use super::parts::animate::animate;
use super::parts::use_hover::use_hover;
use super::parts::use_play_while_seen::use_play_while_seen;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::segments::{Segment, Segments};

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

/// Turns the face at `previous` away and the face at `shown` in.
fn turn(faces: &[NodeRef<Span>], previous: usize, shown: usize, direction: SwapDirection) {
    let leaving = faces.get(previous).and_then(NodeRef::get_untracked);
    let arriving = faces.get(shown).and_then(NodeRef::get_untracked);
    let Some(leaving) = leaving else {
        return;
    };
    let Some(arriving) = arriving else {
        return;
    };
    let timing = timing();
    let leave = leave_keyframes_of(direction);
    let _ = animate(&leaving, &leave, &timing, false);
    let arrive = arrive_keyframes_of(direction);
    let _ = animate(&arriving, &arrive, &timing, false);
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
    #[prop(into, optional)] direction: Signal<SwapDirection>,
    /// How long a phrase rests before the next one turns in, in
    /// milliseconds.
    #[prop(default = DEFAULT_HOLD_MS)]
    hold_ms: u64,
    /// What a screen reader reads in place of the phrases.
    #[prop(optional)]
    label: Option<&'static str>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let seen = use_play_while_seen::<Span>();
    let hover = use_hover();
    let index = RwSignal::new(0_usize);
    let count = phrases.len();
    let has_several = count > 1;
    let faces: Vec<NodeRef<Span>> = phrases.iter().map(|_| NodeRef::new()).collect();
    let faces = StoredValue::new(faces);
    let last_shown = StoredValue::new(0_usize);
    let shown = Signal::derive(move || {
        let current = index.get();
        current % count.max(1)
    });
    let is_turning = Signal::derive(move || {
        let is_playing = seen.is_playing.get();
        let is_hovered = hover.is_hovered().get();
        let can_turn = is_playing && has_several;
        can_turn && !is_hovered
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let _ = index.get();
        if !is_turning.get() {
            return;
        }
        let next = move || index.update(|current| *current = next_index_of(*current, count));
        let timer = start_timeout(next, hold_ms);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        let now_shown = shown.get();
        let turn_direction = direction.get();
        let is_still = seen.is_still.get();
        let previous = last_shown.get_value();
        last_shown.set_value(now_shown);
        let has_turned = previous != now_shown;
        if !has_turned || is_still {
            return;
        }
        faces.with_value(|faces| turn(faces, previous, now_shown, turn_direction));
    });
    if count == 0 {
        return None;
    }
    let joined = phrases.join(", ");
    let spoken = label.map_or(joined, str::to_string);
    let swap_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[SWAP_CLASS, &caller_class])
    };
    let face_views = phrases
        .iter()
        .enumerate()
        .map(|(position, phrase)| {
            let face = faces.with_value(|faces| faces[position]);
            let is_current = move || {
                let current = shown.get() == position;
                current.to_string()
            };
            view! {
                <span
                    node_ref=face
                    aria-hidden="true"
                    data-current=is_current
                    style=format!("transform-origin:{AXIS}")
                    class=FACE_CLASS
                >
                    {*phrase}
                </span>
            }
        })
        .collect_view();
    let view = view! {
        <span
            node_ref=seen.node_ref
            style=format!("perspective:{PERSPECTIVE}")
            class=swap_class
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <span class="sr-only">{spoken}</span>
            {face_views}
        </span>
    };
    Some(view)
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
pub fn TextEffect05() -> impl IntoView {
    let direction = RwSignal::new(SwapDirection::Up);
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps = vec![
        AutoplayStep::new(UP_SHOWN_MS, move || direction.set(SwapDirection::Down)),
        AutoplayStep::new(DOWN_SHOWN_MS, move || direction.set(SwapDirection::Up)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(0.0)
        .on_reset(move || direction.set(SwapDirection::Up))
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let value = Signal::derive(move || value_of(direction.get()));
    let change_direction = Callback::new(move |value: String| direction.set(direction_of(&value)));
    view! {
        <div
            node_ref=autoplay.node_ref
            class="@container flex w-full max-w-[34rem] flex-col gap-5"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <p class="text-2xl leading-tight font-semibold text-balance @md:text-3xl">
                <PerspectiveSwap phrases=&PHRASES direction=direction />
            </p>
            <Segments
                value=value
                segments=directions()
                on_value_change=change_direction
                label="Turn direction"
                class="self-start"
            />
        </div>
    }
}
