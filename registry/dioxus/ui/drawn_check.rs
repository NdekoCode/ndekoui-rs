//! A check that draws itself on a small chip. Reduced motion shows it drawn.

#![allow(
    dead_code,
    reason = "a project uses only some of the tones, entrances and paces"
)]

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;

const CHIP: &str =
    "chip-3d inline-flex size-[18px] shrink-0 items-center justify-center rounded-full";

const STROKE_PATH: &str = "M2.6 6.4 4.9 8.7 9.5 3.6";

/// `EASE_OUT_STRONG`, as CSS writes it.
const EASE_OUT_STRONG: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// `POP`: how long the chip takes to grow in, in milliseconds.
const POP_MS: u64 = 160;

/// The stroke's dashes at `pathLength: 0`, as motion writes them.
const NOT_DRAWN: &str = "0 1";

/// The stroke's dashes at `pathLength: 1`.
const DRAWN: &str = "1 1";

/// The chip's colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckTone {
    #[default]
    Primary,
    Success,
}

/// How the mark arrives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckEntrance {
    /// The chip grows in and its check draws.
    #[default]
    Pop,
    /// The chip is there at once and only its check draws.
    Draw,
    /// The same, the first time the mark is on screen rather than when it
    /// mounts, for a list that can be hidden at the moment the mark lands.
    DrawInView,
}

/// How fast the check draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckPace {
    /// The stroke draws in 280ms after 80ms.
    #[default]
    Quick,
    /// The stroke draws in 320ms after 100ms.
    Calm,
}

/// `TONE_CLASS`.
const fn tone_class_of(tone: DrawnCheckTone) -> &'static str {
    match tone {
        DrawnCheckTone::Primary => "[--chip:var(--primary)]",
        DrawnCheckTone::Success => "[--chip:var(--success)]",
    }
}

/// `DRAW`: how long the stroke takes to draw, then how long it waits
/// first, in milliseconds.
const fn draw_of(pace: DrawnCheckPace) -> (u64, u64) {
    match pace {
        DrawnCheckPace::Quick => (280, 80),
        DrawnCheckPace::Calm => (320, 100),
    }
}

/// Where a part of the mark stands in its entrance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Waiting,
    Moving,
    Done,
}

fn first_phase_of(starts_done: bool) -> Phase {
    if starts_done {
        return Phase::Done;
    }
    Phase::Waiting
}

/// The stroke's dashes in `phase`: none drawn while it waits.
fn dash_array_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Waiting => NOT_DRAWN,
        Phase::Moving | Phase::Done => DRAWN,
    }
}

/// The stroke's style in `phase`: the transition that draws it, while it
/// draws.
fn stroke_style_of(phase: Phase, pace: DrawnCheckPace) -> Option<String> {
    let is_moving = phase == Phase::Moving;
    if !is_moving {
        return None;
    }
    let (duration_ms, delay_ms) = draw_of(pace);
    let transition =
        format!("transition: stroke-dasharray {duration_ms}ms {EASE_OUT_STRONG} {delay_ms}ms");
    Some(transition)
}

/// The chip's look in `phase` as it pops in: from clear and at 70%, or
/// only clear with reduced motion.
fn chip_style_of(phase: Phase, fades: bool) -> String {
    match (phase, fades) {
        (Phase::Waiting, false) => String::from("opacity: 0; transform: scale(0.7)"),
        (Phase::Waiting, true) => String::from("opacity: 0; transform: none"),
        (Phase::Moving, _) => format!(
            "opacity: 1; transform: none; transition: opacity {POP_MS}ms {EASE_OUT_STRONG}, \
             transform {POP_MS}ms {EASE_OUT_STRONG}"
        ),
        (Phase::Done, _) => String::from("opacity: 1; transform: none"),
    }
}

/// A part of the mark as it enters: where it stands, and its element once
/// mounted.
#[derive(Clone, Copy)]
struct Entrance {
    phase: Signal<Phase>,
    element: Signal<Option<Rc<MountedData>>>,
}

impl Entrance {
    fn mounted(self, event: MountedEvent) {
        let mut element = self.element;
        element.set(Some(event.data()));
    }
}

/// Plays an entrance once `is_cued` and its element has mounted, unless it
/// `starts_done`. It is done `moves_ms` after it starts.
fn use_entrance(is_cued: bool, starts_done: bool, moves_ms: u64) -> Entrance {
    let phase = use_signal(|| first_phase_of(starts_done));
    let element = use_signal(|| None::<Rc<MountedData>>);
    let timeouts = use_timeouts();
    let has_started = use_hook(|| Rc::new(Cell::new(false)));
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|is_cued| {
        let mounted = element();
        let is_waiting = *phase.peek() == Phase::Waiting;
        let is_free = !has_started.get();
        let should_start = is_cued && is_waiting && is_free;
        if !should_start {
            return;
        }
        let Some(mounted) = mounted else {
            return;
        };
        has_started.set(true);
        let mut phase = phase;
        spawn(async move {
            // Reading the element makes the page compute its waiting look,
            // so its next look moves from it.
            let _ = mounted.get_client_rect().await;
            phase.set(Phase::Moving);
            timeouts.schedule(move || phase.set(Phase::Done), moves_ms);
        });
    }));
    Entrance { phase, element }
}

/// The check's stroke: it draws once `is_cued`, or is drawn from the start.
#[component]
fn Stroke(pace: DrawnCheckPace, is_cued: bool, starts_drawn: bool) -> Element {
    let (duration_ms, delay_ms) = draw_of(pace);
    let moves_ms = duration_ms + delay_ms;
    let stroke = use_entrance(is_cued, starts_drawn, moves_ms);
    let phase = (stroke.phase)();
    let dash_array = dash_array_of(phase);
    let style = stroke_style_of(phase, pace);

    rsx! {
        svg { "aria-hidden": "true", view_box: "0 0 12 12", class: "size-3",
            path {
                d: STROKE_PATH,
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.9",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "pathLength": "1",
                stroke_dashoffset: "0",
                stroke_dasharray: dash_array,
                style,
                onmounted: move |event| stroke.mounted(event),
            }
        }
    }
}

/// A check that draws itself on a small chip. Reduced motion shows it
/// drawn. `Pop` grows the chip in as its check draws; `Draw` only draws the
/// check; `DrawInView` draws it the first time the mark is on screen.
#[component]
pub fn DrawnCheck(
    #[props(default)] tone: DrawnCheckTone,
    /// Read by screen readers. Leave it out when the row already says it is
    /// done or selected.
    #[props(into)]
    label: Option<String>,
    #[props(default)] entrance: DrawnCheckEntrance,
    #[props(default)] pace: DrawnCheckPace,
    #[props(into)] class: Option<String>,
    /// Present on the first render of an `AnimatePresence initial={false}`:
    /// the mark is simply there, with no entrance.
    #[props(default)]
    starts_at_rest: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    // The preference the page knows as the mark mounts: false while the
    // page is first drawn, as motion picks the first look on the first
    // render.
    let fades = use_hook(|| *should_reduce_motion.peek());
    let starts_drawn = fades || starts_at_rest;
    let mut is_seen = use_signal(|| false);
    let chip = use_entrance(true, starts_at_rest, POP_MS);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CHIP, tone_class_of(tone), &caller_classes]);
    let shown_label = label.filter(|text| !text.is_empty());
    let has_label = shown_label.is_some();
    let is_hidden = !has_label;
    let hidden_text = is_hidden.to_string();
    let read_label = rsx! {
        if let Some(text) = shown_label {
            span { class: "sr-only", "{text}" }
        }
    };

    match entrance {
        DrawnCheckEntrance::DrawInView => rsx! {
            span {
                "aria-hidden": hidden_text,
                class: classes,
                onvisible: move |event| {
                    let is_on_screen = event.is_intersecting().unwrap_or_default();
                    if is_on_screen {
                        is_seen.set(true);
                    }
                },
                Stroke { pace, is_cued: is_seen(), starts_drawn }
                {read_label}
            }
        },
        DrawnCheckEntrance::Draw => rsx! {
            span { "aria-hidden": hidden_text, class: classes,
                Stroke { pace, is_cued: true, starts_drawn }
                {read_label}
            }
        },
        DrawnCheckEntrance::Pop => {
            let style = chip_style_of((chip.phase)(), fades);
            rsx! {
                span {
                    "aria-hidden": hidden_text,
                    class: classes,
                    style,
                    onmounted: move |event| chip.mounted(event),
                    Stroke { pace, is_cued: true, starts_drawn }
                    {read_label}
                }
            }
        }
    }
}
