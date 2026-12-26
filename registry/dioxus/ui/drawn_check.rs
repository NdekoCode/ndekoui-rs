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

const EASE_OUT_STRONG: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const POP_MS: u64 = 160;

const NOT_DRAWN: &str = "0 1";

const DRAWN: &str = "1 1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckTone {
    #[default]
    Primary,
    Success,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckEntrance {
    #[default]
    Pop,
    Draw,
    DrawInView,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckPace {
    #[default]
    Quick,
    Calm,
}

const fn tone_class_of(tone: DrawnCheckTone) -> &'static str {
    match tone {
        DrawnCheckTone::Primary => "[--chip:var(--primary)]",
        DrawnCheckTone::Success => "[--chip:var(--success)]",
    }
}

const fn draw_of(pace: DrawnCheckPace) -> (u64, u64) {
    match pace {
        DrawnCheckPace::Quick => (280, 80),
        DrawnCheckPace::Calm => (320, 100),
    }
}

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

fn dash_array_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Waiting => NOT_DRAWN,
        Phase::Moving | Phase::Done => DRAWN,
    }
}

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

fn use_entrance(is_cued: bool, starts_done: bool, moves_ms: u64) -> Entrance {
    let phase = use_signal(|| first_phase_of(starts_done));
    let element = use_signal(|| None::<Rc<MountedData>>);
    let timeouts = use_timeouts();
    let has_started = use_hook(|| Rc::new(Cell::new(false)));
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
            let _ = mounted.get_client_rect().await;
            phase.set(Phase::Moving);
            timeouts.schedule(move || phase.set(Phase::Done), moves_ms);
        });
    }));
    Entrance { phase, element }
}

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

#[component]
pub fn DrawnCheck(
    #[props(default)] tone: DrawnCheckTone,
    #[props(into)] label: Option<String>,
    #[props(default)] entrance: DrawnCheckEntrance,
    #[props(default)] pace: DrawnCheckPace,
    #[props(into)] class: Option<String>,
    #[props(default)] starts_at_rest: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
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
