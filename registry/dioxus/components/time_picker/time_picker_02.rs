use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::time_picker::{HourCycle, TimePicker, time_text_of};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-col gap-5 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const TRACK: &str = "bg-foreground/[0.04] relative h-14 overflow-hidden rounded-lg";

const BLOCK: &str = "absolute inset-y-1 flex items-center overflow-hidden rounded-md text-xs font-medium max-sm:justify-center sm:px-2 transition-[left,width,background-color] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const HOUR: u16 = 60;

const DAY_START: u16 = 8 * HOUR;

const DAY_END: u16 = 20 * HOUR;

const MARKS: [u16; 5] = [8, 11, 14, 17, 20];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Booking {
    name: &'static str,
    from: u16,
    to: u16,
}

const BOOKINGS: [Booking; 3] = [
    Booking {
        name: "Choir",
        from: 9 * HOUR,
        to: 11 * HOUR,
    },
    Booking {
        name: "Pottery",
        from: 13 * HOUR,
        to: 15 * HOUR,
    },
    Booking {
        name: "Board",
        from: 18 * HOUR,
        to: 20 * HOUR,
    },
];

fn lengths() -> Vec<Segment> {
    vec![
        Segment::new("30", "30 min"),
        Segment::new("60", "1 hour"),
        Segment::new("90", "1 h 30"),
        Segment::new("120", "2 hours"),
    ]
}

fn clash_of(from: u16, to: u16) -> Option<Booking> {
    let mut bookings = BOOKINGS.into_iter();
    bookings.find(|booking| from < booking.to && to > booking.from)
}

fn problem_of(from: u16, to: u16) -> Option<String> {
    if to > DAY_END {
        return Some("The hall closes at 20:00.".to_string());
    }
    let booking = clash_of(from, to)?;
    let until = time_text_of(booking.to, HourCycle::TwentyFour);
    Some(format!("{} has the hall until {until}.", booking.name))
}

fn next_free_of(length: u16) -> Option<u16> {
    let mut starts = (DAY_START..DAY_END).step_by(15);
    starts.find(|start| problem_of(*start, start + length).is_none())
}

fn block_style_of(from: u16, to: u16) -> String {
    let whole = f64::from(DAY_END - DAY_START);
    let left = f64::from(from.saturating_sub(DAY_START)) / whole * 100.0;
    let width = f64::from(to - from) / whole * 100.0;
    format!("left:{left:.2}%;width:{width:.2}%")
}

fn tone_of(has_problem: bool) -> &'static str {
    if has_problem {
        return "bg-[color-mix(in_oklab,var(--destructive)_14%,var(--card))] text-destructive-ink";
    }
    "bg-primary text-primary-foreground"
}

fn span_text_of(from: u16, to: u16) -> String {
    let start = time_text_of(from, HourCycle::TwentyFour);
    let end = time_text_of(to, HourCycle::TwentyFour);
    format!("{start} to {end}")
}

fn title_of(is_booked: bool) -> &'static str {
    if is_booked {
        return "The hall is yours";
    }
    "Book the village hall"
}

#[component]
pub fn TimePicker02() -> Element {
    let mut start = use_signal(|| Some(14 * HOUR));
    let mut length = use_signal(|| "60".to_string());
    let mut is_booked = use_signal(|| false);
    let minutes: u16 = length.read().parse().unwrap_or(HOUR);
    let from = start().unwrap_or(DAY_START);
    let to = from + minutes;
    let problem = problem_of(from, to);
    let has_problem = problem.is_some();
    let problem_text = problem.unwrap_or_default();
    let is_blocked = has_problem || start().is_none();
    let free = next_free_of(minutes);
    rsx! {
        section { aria_label: "Hall booking", class: CARD,
            div {
                h3 { "aria-live": "polite", class: "text-sm font-medium", "{title_of(is_booked())}" }
                p { class: "text-muted-foreground text-xs tabular-nums", "Thursday 14 May, {span_text_of(from, to)}" }
            }
            div {
                div { class: TRACK, "aria-hidden": "true",
                    for booking in BOOKINGS {
                        span {
                            key: "{booking.name}",
                            class: cn(&[BLOCK, "bg-foreground/[0.09] text-foreground/75"]),
                            style: block_style_of(booking.from, booking.to),
                            span { class: "truncate", "{booking.name}" }
                        }
                    }
                    span { class: cn(&[BLOCK, tone_of(has_problem)]), style: block_style_of(from, to),
                        span { class: "truncate", "You" }
                    }
                }
                div { "aria-hidden": "true", class: "text-muted-foreground mt-1 flex justify-between text-[11px] tabular-nums",
                    for mark in MARKS {
                        span { key: "{mark}", "{mark}:00" }
                    }
                }
            }
            if is_booked() {
                Button { variant: ButtonVariant::Outline, onclick: move |_| is_booked.set(false), "Change the time" }
            } else {
                div { class: "grid gap-4 sm:grid-cols-[9rem_1fr]",
                    TimePicker {
                        label: "Starts at",
                        value: start(),
                        hour_cycle: HourCycle::TwentyFour,
                        minute_step: 15,
                        min: DAY_START,
                        max: DAY_END - 30,
                        on_value_change: move |next: Option<u16>| start.set(next),
                    }
                    div { class: "flex flex-col gap-1.5",
                        span { class: "text-[13px] font-medium", "For how long" }
                        Segments {
                            label: "For how long",
                            value: length(),
                            segments: lengths(),
                            on_value_change: move |next: String| length.set(next),
                        }
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    p { "aria-live": "polite", class: "text-destructive-ink min-w-40 flex-1 text-xs",
                        "{problem_text}"
                    }
                    if has_problem {
                        Button {
                            variant: ButtonVariant::Outline,
                            disabled: free.is_none(),
                            onclick: move |_| start.set(free),
                            "Take the next free time"
                        }
                    }
                    Button { disabled: is_blocked, onclick: move |_| is_booked.set(true), "Book the hall" }
                }
            }
        }
    }
}
