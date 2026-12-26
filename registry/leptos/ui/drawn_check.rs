#![allow(
    dead_code,
    reason = "a project uses only some of the tones, entrances and paces"
)]

use leptos::html::Span;
use leptos::prelude::*;
use leptos::svg::Path;
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_seen;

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

fn use_entrance(
    is_cued: Signal<bool>,
    starts_done: bool,
    moves_ms: u64,
    read_element: impl Fn() -> bool + 'static,
) -> RwSignal<Phase> {
    let first = first_phase_of(starts_done);
    let phase = RwSignal::new(first);
    let timeouts = use_timeouts();
    Effect::new(move |_| {
        let is_cued_now = is_cued.get();
        let is_waiting = phase.get_untracked() == Phase::Waiting;
        let should_start = is_cued_now && is_waiting;
        if !should_start {
            return;
        }
        let is_mounted = read_element();
        if !is_mounted {
            return;
        }
        phase.set(Phase::Moving);
        timeouts.schedule(move || phase.set(Phase::Done), moves_ms);
    });
    phase
}

#[component]
fn Stroke(pace: DrawnCheckPace, is_cued: Signal<bool>, starts_drawn: bool) -> impl IntoView {
    let path = NodeRef::<Path>::new();
    let (duration_ms, delay_ms) = draw_of(pace);
    let read_path = move || {
        let Some(element) = path.get() else {
            return false;
        };
        let _ = element.get_bounding_client_rect();
        true
    };
    let moves_ms = duration_ms + delay_ms;
    let phase = use_entrance(is_cued, starts_drawn, moves_ms, read_path);
    let dash_array = move || dash_array_of(phase.get());
    let style = move || stroke_style_of(phase.get(), pace);

    view! {
        <svg aria-hidden="true" viewBox="0 0 12 12" class="size-3">
            <path
                node_ref=path
                d=STROKE_PATH
                fill="none"
                stroke="currentColor"
                stroke-width="1.9"
                stroke-linecap="round"
                stroke-linejoin="round"
                pathLength="1"
                stroke-dashoffset="0"
                stroke-dasharray=dash_array
                style=style
            ></path>
        </svg>
    }
}

#[component]
pub fn DrawnCheck(
    #[prop(optional)] tone: DrawnCheckTone,
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(optional)] entrance: DrawnCheckEntrance,
    #[prop(optional)] pace: DrawnCheckPace,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] starts_at_rest: bool,
) -> impl IntoView {
    let fades = use_prefers_reduced_motion().get_untracked();
    let starts_drawn = fades || starts_at_rest;
    let chip = NodeRef::<Span>::new();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CHIP, tone_class_of(tone), &caller_classes])
    };
    let shown_label = move || {
        let text = label.get();
        text.filter(|text| !text.is_empty())
    };
    let is_hidden = move || {
        let has_label = shown_label().is_some();
        let is_hidden = !has_label;
        is_hidden.to_string()
    };
    let read_label = move || {
        let text = shown_label()?;
        let read = view! { <span class="sr-only">{text}</span> };
        Some(read)
    };
    let on_mount = Signal::stored(true);
    match entrance {
        DrawnCheckEntrance::DrawInView => {
            let is_seen = use_seen(chip);
            view! {
                <span node_ref=chip aria-hidden=is_hidden class=classes>
                    <Stroke pace=pace is_cued=is_seen starts_drawn=starts_drawn />
                    {read_label}
                </span>
            }
            .into_any()
        }
        DrawnCheckEntrance::Draw => view! {
            <span aria-hidden=is_hidden class=classes>
                <Stroke pace=pace is_cued=on_mount starts_drawn=starts_drawn />
                {read_label}
            </span>
        }
        .into_any(),
        DrawnCheckEntrance::Pop => {
            let read_chip = move || {
                let Some(element) = chip.get() else {
                    return false;
                };
                let _ = element.offset_height();
                true
            };
            let phase = use_entrance(on_mount, starts_at_rest, POP_MS, read_chip);
            let style = move || chip_style_of(phase.get(), fades);
            view! {
                <span node_ref=chip aria-hidden=is_hidden class=classes style=style>
                    <Stroke pace=pace is_cued=on_mount starts_drawn=starts_drawn />
                    {read_label}
                </span>
            }
            .into_any()
        }
    }
}
