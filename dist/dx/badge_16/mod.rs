use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::segments::{Segment, Segments};

use self::parts::seal_ring::{TOP_EM, js_round, ring_of};
use self::parts::use_hover::use_hover;
use self::parts::use_play_while_seen::use_play_while_seen;

/// The ring is one turn long at normal speed over this many seconds, and
/// the speed it turns at is a playback rate of it.
const TURN_SECONDS: f64 = 60.0;

const DEFAULT_SECONDS_PER_TURN: f64 = 28.0;

const SEAL_CLASS: &str =
    "hairline-ring relative size-[11em] overflow-hidden rounded-full p-0 ring-current/25";

const RING_CLASS: &str = "absolute inset-0 select-none *:absolute *:top-[calc(50%-var(--r))] *:left-[calc(50%-0.5em)] *:h-(--r) *:w-[1em] *:origin-bottom *:text-center *:leading-none";

/// Where the script takes the mark of the ring.
const MARK_SLOT: &str = "__MARK__";

/// What tells the script the ring goes away.
const CLOSE: &str = "close";

/// Turns the ring with the Web Animations API, one turn repeated without
/// end and paused, then takes `[rate, shouldTurn]` messages: the speed
/// changes without a jump, and the turn plays or holds. The script runs in
/// the page, since Dioxus desktop and mobile run Rust outside the webview.
const TURN: &str = r#"
await new Promise(requestAnimationFrame);
const element = document.querySelector(`[data-ndekoui-ring="__MARK__"]`);
if (!element?.animate) {
  return;
}
const keyframes = [{ transform: "rotate(0deg)" }, { transform: "rotate(360deg)" }];
const turn = element.animate(keyframes, { duration: 60000, iterations: Infinity });
turn.pause();
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  const [rate, shouldTurn] = message;
  turn.updatePlaybackRate(rate);
  if (shouldTurn) {
    turn.play();
  } else {
    turn.pause();
  }
}
turn.cancel();
"#;

/// The number of the next ring.
static NEXT_RING: AtomicU64 = AtomicU64::new(0);

fn next_ring_number() -> u64 {
    NEXT_RING.fetch_add(1, Ordering::Relaxed)
}

/// The letters stand in a ring that has the size of the seal's text. When
/// a long phrase makes them smaller, the ring is given the smaller text
/// size and the top of the letters is measured in it.
fn ring_style_of(scale: f64) -> String {
    let size = js_round(scale * 1000.0) / 1000.0;
    let top = js_round((TOP_EM / size) * 1000.0) / 1000.0;
    format!("font-size:{size}em;--r:{top}em")
}

fn rate_of(seconds_per_turn: f64) -> f64 {
    let is_finite = seconds_per_turn.is_finite();
    let is_positive = seconds_per_turn > 0.0;
    let is_usable = is_finite && is_positive;
    if !is_usable {
        return TURN_SECONDS / DEFAULT_SECONDS_PER_TURN;
    }
    TURN_SECONDS / seconds_per_turn
}

/// The turning ring: give it `mark()` as its `data-ndekoui-ring` attribute,
/// and its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
struct Turn {
    number: u64,
    is_mounted: Signal<bool>,
}

impl Turn {
    /// The ring's `data-ndekoui-ring` attribute, once it has mounted, so the
    /// server render matches React's.
    fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }

    fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// Turns the ring at `rate` while `should_turn`, from the time it is in the
/// page; it stops for good when the seal goes away.
fn use_turn(rate: f64, should_turn: bool) -> Turn {
    let number = use_hook(next_ring_number);
    let is_mounted = use_signal(|| false);
    let mut running = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run after mount, and never on the server.
    use_effect(use_reactive(
        (&rate, &should_turn),
        move |(rate, should_turn)| {
            let has_mounted = is_mounted();
            if !has_mounted {
                return;
            }
            let has_script = running.peek().is_some();
            if !has_script {
                let mark = number.to_string();
                let source = TURN.replace(MARK_SLOT, &mark);
                let started = document::eval(&source);
                running.set(Some(started));
            }
            let script = *running.peek();
            if let Some(script) = script {
                let _ = script.send((rate, should_turn));
            }
        },
    ));
    use_drop(move || {
        let script = *running.peek();
        if let Some(script) = script {
            let _ = script.send(CLOSE);
        }
    });
    Turn { number, is_mounted }
}

/// A round seal in one colour: a line of text turns slowly round a label
/// that stays still. The ring is one element turned by a transform that the
/// browser runs off the main thread, and it holds wherever nobody can read
/// it. The seal is read as one image.
#[component]
fn Seal(
    /// The line that turns round the ring.
    text: &'static str,
    /// The word at the centre, which stays still.
    label: &'static str,
    /// How long one full turn takes, in seconds.
    seconds_per_turn: f64,
    /// Stops the ring. It also holds off screen, in a hidden tab, under the
    /// pointer and under reduced motion.
    is_turning: bool,
) -> Element {
    let seen = use_play_while_seen();
    let hover = use_hover();
    let is_free = !hover.is_hovered();
    let is_shown = seen.is_playing && is_turning;
    let should_turn = is_shown && is_free;
    let rate = rate_of(seconds_per_turn);
    let turn = use_turn(rate, should_turn);
    let ring = ring_of(text);
    let aria_label = format!("{label}, {text}");
    let ring_style = ring_style_of(ring.scale);
    rsx! {
        span {
            class: "inline-flex shrink-0",
            "data-ndekoui-seen": seen.mark(),
            onmounted: move |event| seen.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            Badge {
                variant: BadgeVariant::Default,
                role: "img",
                "aria-label": aria_label,
                class: SEAL_CLASS,
                span {
                    "aria-hidden": "true",
                    style: ring_style,
                    class: RING_CLASS,
                    "data-ndekoui-ring": turn.mark(),
                    onmounted: move |event| turn.on_mounted(event),
                    for (index, letter) in ring.letters.into_iter().enumerate() {
                        span { key: "{index}", style: "rotate:{letter.angle}deg", "{letter.char}" }
                    }
                }
                span {
                    "aria-hidden": "true",
                    class: "absolute inset-[2em] rounded-full bg-current/7",
                }
                span { class: "relative w-[5.6em] text-center text-[1.15em] leading-tight font-semibold text-balance",
                    {label}
                }
            }
        }
    }
}

/// How fast the seal turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    Calm,
    Quick,
    Paused,
}

fn paces() -> Vec<Segment> {
    vec![
        Segment::new("calm", "Calm"),
        Segment::new("quick", "Quick"),
        Segment::new("paused", "Paused"),
    ]
}

fn value_of(pace: Pace) -> &'static str {
    match pace {
        Pace::Calm => "calm",
        Pace::Quick => "quick",
        Pace::Paused => "paused",
    }
}

fn pace_of(value: &str) -> Pace {
    match value {
        "quick" => Pace::Quick,
        "paused" => Pace::Paused,
        _ => Pace::Calm,
    }
}

fn seconds_per_turn_of(pace: Pace) -> f64 {
    match pace {
        Pace::Quick => 9.0,
        _ => 28.0,
    }
}

/// Long enough at each pace for the difference to be seen before the
/// demonstration goes round again.
const CALM_SHOWN_MS: f64 = 6000.0;

const QUICK_SHOWN_MS: f64 = 5000.0;

/// A seal whose ring of text turns round its label, calm then quick on its
/// own until a pointer rests on it, or at the pace a person picks.
#[component]
pub fn Badge16() -> Element {
    let mut pace = use_signal(|| Pace::Calm);
    let hover = use_hover();
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(CALM_SHOWN_MS, move || pace.set(Pace::Quick)),
            AutoplayStep::new(QUICK_SHOWN_MS, move || pace.set(Pace::Calm)),
        ],
        AutoplayOptions::new()
            .loop_after(0.0)
            .on_reset(move || pace.set(Pace::Calm))
            .enabled(!hover.is_hovered()),
    );
    let kept = use_kept_height();
    let choose = move |value: String| pace.set(pace_of(&value));
    let shown = pace();
    let is_turning = shown != Pace::Paused;
    rsx! {
        div {
            class: "flex w-full max-w-[22rem] flex-col items-center gap-5",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            Seal {
                text: "Roasted in Goma",
                label: "Small batch",
                seconds_per_turn: seconds_per_turn_of(shown),
                is_turning,
            }
            Segments {
                value: value_of(shown),
                segments: paces(),
                on_value_change: choose,
                label: "Turning pace",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
