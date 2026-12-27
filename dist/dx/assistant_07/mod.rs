use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CalendarCheckIcon, UndoIcon};

use crate::components::button::{Button, ButtonVariant};
use crate::components::segments::{Segment, Segments};

use self::parts::panel::{ENTER, HINT, PICK, PanelCard, WELL};

const FIRST: usize = 540;

const LAST: usize = 1_020;

const NOW: usize = 585;

const STEP: usize = 30;

const PIXELS_PER_HOUR: usize = 44;

const MOST_SLOTS: usize = 4;

struct Event {
    title: &'static str,
    from: usize,
    to: usize,
}

static EVENTS: [Event; 4] = [
    Event {
        title: "Team review",
        from: 540,
        to: 600,
    },
    Event {
        title: "Call with Halden Prints",
        from: 660,
        to: 705,
    },
    Event {
        title: "Lunch",
        from: 750,
        to: 810,
    },
    Event {
        title: "Workshop visit",
        from: 900,
        to: 990,
    },
];

const LENGTHS: [(&str, &str); 3] = [("30", "30 min"), ("45", "45 min"), ("60", "1 hour")];

const MOMENTS: [(&str, &str); 3] = [
    ("any", "Any time"),
    ("morning", "Morning"),
    ("afternoon", "Afternoon"),
];

fn is_free(from: usize, to: usize) -> bool {
    let mut events = EVENTS.iter();
    events.all(|event| to <= event.from || from >= event.to)
}

fn is_in_moment(from: usize, moment: &str) -> bool {
    match moment {
        "morning" => from < 720,
        "afternoon" => from >= 720,
        _ => true,
    }
}

fn slots_of(length: usize, moment: &str) -> Vec<usize> {
    let mut slots: Vec<usize> = Vec::new();
    let mut from = FIRST;
    while from + length <= LAST {
        let is_ahead = from >= NOW;
        let is_open = is_free(from, from + length);
        let is_fresh = slots.last().is_none_or(|last| from >= last + length + STEP);
        if is_ahead && is_open && is_fresh && is_in_moment(from, moment) {
            slots.push(from);
        }
        from += STEP;
    }
    slots.truncate(MOST_SLOTS);
    slots
}

fn clock_of(minute: usize) -> String {
    let hours = minute / 60;
    let minutes = minute % 60;
    format!("{hours:02}:{minutes:02}")
}

fn range_of(from: usize, length: usize) -> String {
    let start = clock_of(from);
    let end = clock_of(from + length);
    format!("{start} to {end}")
}

fn reason_of(from: usize, length: usize) -> &'static str {
    let to = from + length;
    let has_rest_before = is_free(from.saturating_sub(STEP), to);
    let has_rest_after = is_free(from, to + STEP);
    match (has_rest_before, has_rest_after) {
        (true, true) => "Half an hour free on both sides",
        (true, false) => "Free before, a meeting soon after",
        (false, true) => "Right after a meeting, free later",
        (false, false) => "Fits between two meetings",
    }
}

fn length_of(value: &str) -> usize {
    value.parse().unwrap_or(STEP)
}

fn segments_of(options: [(&'static str, &'static str); 3]) -> Vec<Segment> {
    let segments = options.into_iter();
    segments
        .map(|(value, label)| Segment::new(value, label))
        .collect()
}

fn pixels_of(minutes: usize) -> usize {
    minutes * PIXELS_PER_HOUR / 60
}

fn place_of(from: usize, to: usize) -> String {
    let top = pixels_of(from - FIRST);
    let height = pixels_of(to - from) - 2;
    format!("top:{top}px;height:{height}px")
}

fn hour_place_of(hour: usize) -> String {
    let top = pixels_of(hour * 60 - FIRST);
    format!("top:{top}px")
}

fn event_class_of(event: &Event) -> &'static str {
    if event.to <= NOW {
        return "bg-foreground/5 text-muted-foreground absolute inset-x-0 overflow-hidden rounded-md px-2 py-0.5 text-xs";
    }
    "bg-foreground/10 absolute inset-x-0 overflow-hidden rounded-md px-2 py-0.5 text-xs"
}

fn slot_class_of(is_picked: bool) -> String {
    let base = "flex w-full cursor-pointer flex-col gap-0.5 px-3 py-2.5";
    if is_picked {
        return cn(&[PICK, base, "bg-primary/10"]);
    }
    cn(&[
        PICK,
        base,
        "bg-foreground/[0.03] hover:bg-foreground/[0.06]",
    ])
}

fn preview_class_of(is_booked: bool) -> String {
    let base = "absolute inset-x-0 overflow-hidden rounded-md px-2 py-0.5 text-xs font-medium transition-[top,height,background-color,color] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";
    if is_booked {
        return cn(&[ENTER, base, "bg-primary text-primary-foreground"]);
    }
    cn(&[ENTER, base, "bg-primary/15 text-foreground"])
}

#[component]
pub fn Assistant07() -> Element {
    let mut length = use_signal(|| "45".to_string());
    let mut moment = use_signal(|| "any".to_string());
    let mut picked = use_signal(|| None::<usize>);
    let mut is_booked = use_signal(|| false);
    let minutes = length_of(&length.read());
    let slots = slots_of(minutes, &moment.read());
    let chosen = picked();
    let booked = is_booked();

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "A moment with Jonas",
            hint: "Thursday. The times come from the gaps in both calendars.",
            note: "Fictional calendar.",
            div { class: "grid gap-5 sm:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]",
                div { class: "flex flex-col gap-3",
                    if booked {
                        div { role: "status", class: cn(&[WELL, ENTER, "flex flex-col items-start gap-3 p-4 text-[13px]"]),
                            CalendarCheckIcon { class: "text-success-foreground size-5" }
                            p { "Booked, {range_of(chosen.unwrap_or(FIRST), minutes)}. Jonas gets the invitation." }
                            Button { variant: ButtonVariant::Outline, onclick: move |_| is_booked.set(false),
                                UndoIcon {}
                                "Take it back"
                            }
                        }
                    } else {
                        Segments {
                            value: length(),
                            segments: segments_of(LENGTHS),
                            label: "Length of the meeting",
                            on_value_change: move |next: String| {
                                length.set(next);
                                picked.set(None);
                            },
                        }
                        Segments {
                            value: moment(),
                            segments: segments_of(MOMENTS),
                            label: "Part of the day",
                            on_value_change: move |next: String| {
                                moment.set(next);
                                picked.set(None);
                            },
                        }
                        div { "aria-live": "polite", class: "flex flex-col gap-1.5",
                            if slots.is_empty() {
                                p { class: "text-muted-foreground py-6 text-center text-[13px]", "No gap is long enough. Try a shorter meeting." }
                            }
                            for from in slots.iter().copied() {
                                button {
                                    key: "{from}-{minutes}",
                                    r#type: "button",
                                    aria_pressed: "{chosen == Some(from)}",
                                    class: slot_class_of(chosen == Some(from)),
                                    onclick: move |_| picked.set(Some(from)),
                                    span { class: "text-[13px] font-medium tabular-nums", {range_of(from, minutes)} }
                                    span { class: HINT, {reason_of(from, minutes)} }
                                }
                            }
                        }
                        Button { disabled: chosen.is_none(), onclick: move |_| is_booked.set(true), "Book this time" }
                    }
                }
                div { class: "relative ms-11 mt-2 mb-2", style: "height:{pixels_of(LAST - FIRST)}px",
                    for hour in 9..=17 {
                        div {
                            key: "{hour}",
                            "aria-hidden": "true",
                            class: "bg-foreground/[0.07] absolute inset-x-0 h-px",
                            style: hour_place_of(hour),
                            span { class: "text-muted-foreground absolute -left-11 -translate-y-1/2 text-xs tabular-nums", {clock_of(hour * 60)} }
                        }
                    }
                    for event in EVENTS.iter() {
                        div { key: "{event.title}", class: event_class_of(event), style: place_of(event.from, event.to),
                            span { class: "block truncate", "{event.title}" }
                        }
                    }
                    if let Some(from) = chosen {
                        div { class: preview_class_of(booked), style: place_of(from, from + minutes),
                            span { class: "block truncate", "With Jonas" }
                        }
                    }
                    div {
                        "aria-hidden": "true",
                        class: "bg-destructive pointer-events-none absolute inset-x-0 h-px",
                        style: "top:{pixels_of(NOW - FIRST)}px",
                        span { class: "bg-destructive absolute -left-1 size-2 -translate-y-[3.5px] rounded-full" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
