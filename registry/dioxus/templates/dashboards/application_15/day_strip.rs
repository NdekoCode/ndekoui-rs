use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;

use super::data::{EventKind, STRIP, StripDay, events_of_day, kind_word_of};
use super::roving::roving_target_of;

/// Focuses what a selector finds in the section a scope selects. It takes the scope and the
/// selector.
const FOCUS_IN: &str = r#"
const [scope, selector] = await dioxus.recv();
document.querySelector(scope)?.querySelector(selector)?.focus();
"#;

const KINDS: [EventKind; 3] = [EventKind::Call, EventKind::Demo, EventKind::Deadline];

const MAX_DOTS: usize = 3;

const DAY: &str = "focus-visible:ring-ring/25 flex h-16 cursor-pointer flex-col items-center justify-center gap-1 rounded-lg transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const DAY_NUMBER: &str = "inline-flex size-6 items-center justify-center rounded-full text-[13px] font-medium tabular-nums";

fn kind_dot_of(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Call => "bg-info",
        EventKind::Demo => "bg-primary",
        EventKind::Deadline => "bg-warning",
    }
}

fn is_weekend_day(day: &StripDay) -> bool {
    let is_saturday = day.weekday == "Sat";
    let is_sunday = day.weekday == "Sun";
    is_saturday || is_sunday
}

fn selected_class_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
}

fn weekday_tone_of(is_weekend: bool) -> &'static str {
    if is_weekend {
        return "text-muted-foreground/60";
    }
    "text-muted-foreground"
}

fn today_class_of(is_today: bool) -> &'static str {
    if is_today {
        return "bg-primary text-primary-foreground";
    }
    ""
}

fn tab_index_of(index: usize, owner: usize) -> i32 {
    if index == owner {
        return 0;
    }
    -1
}

fn day_press_of(index: usize) -> String {
    format!("day-{index}")
}

fn is_day_pressed(pressed: Option<&str>, index: usize) -> bool {
    let press = day_press_of(index);
    pressed == Some(press.as_str())
}

fn focus_in(scope: &str, selector: &str) {
    let script = document::eval(FOCUS_IN);
    let _ = script.send((scope, selector));
}

/// One day of the strip: its weekday, its date, and a dot for each of its first three events.
#[component]
fn DayCell(
    day: StripDay,
    is_selected: bool,
    is_pressed: bool,
    tab_index: i32,
    on_select: EventHandler<usize>,
    on_focus_day: EventHandler<usize>,
) -> Element {
    let index = day.index;
    let events = events_of_day(index);
    let is_today = index == 0;
    let is_weekend = is_weekend_day(&day);
    let shown_count = events.len().min(MAX_DOTS);
    let dots = &events[..shown_count];
    let event_count = count_of(events.len(), "event", None);
    let spoken = format!("{}, {event_count}", day.spoken);
    let day_class = cn(&[
        DAY,
        selected_class_of(is_selected),
        pressed_quiet_of(is_pressed),
    ]);
    let weekday_class = cn(&["text-xs", weekday_tone_of(is_weekend)]);
    let number_class = cn(&[DAY_NUMBER, today_class_of(is_today)]);
    rsx! {
        button {
            r#type: "button",
            "data-day": "{index}",
            aria_label: spoken,
            aria_pressed: "{is_selected}",
            tabindex: "{tab_index}",
            onclick: move |_| on_select.call(index),
            onfocus: move |_| on_focus_day.call(index),
            class: day_class,
            span { class: weekday_class, "{day.weekday}" }
            span { class: number_class, "{day.day_of_month}" }
            span {
                "aria-hidden": "true",
                class: "flex h-1.5 items-center gap-0.5",
                for event in dots.iter() {
                    span {
                        key: "{event.id}",
                        class: cn(&["size-1.5 rounded-full", kind_dot_of(event.kind)]),
                    }
                }
            }
        }
    }
}

/// What is planned on the day picked, which fades in when the day changes.
#[component]
fn Agenda(#[props(!optional)] day_index: Option<usize>) -> Element {
    let Some(day_index) = day_index else {
        return rsx! {
            p { class: "text-muted-foreground px-1 py-2 text-xs",
                "Select a day to see what is planned"
            }
        };
    };
    let day = &STRIP[day_index];
    let events = events_of_day(day_index);
    let has_events = !events.is_empty();
    let keyed = [day_index];
    rsx! {
        for index in keyed {
            div {
                key: "{index}",
                class: "flex flex-col gap-1.5 px-1 py-2 transition-opacity duration-300 starting:opacity-0",
                p { class: "text-xs font-medium", "{day.spoken}" }
                if !has_events {
                    p { class: "text-muted-foreground text-xs", "Nothing planned" }
                }
                for event in events.iter() {
                    p {
                        key: "{event.id}",
                        class: "flex items-center gap-2 text-[13px]",
                        span {
                            "aria-hidden": "true",
                            class: cn(&["size-1.5 shrink-0 rounded-full", kind_dot_of(event.kind)]),
                        }
                        span { class: "text-muted-foreground w-11 shrink-0 text-xs tabular-nums",
                            "{event.time}"
                        }
                        span { class: "min-w-0 flex-1 truncate", "{event.title}" }
                        span { class: "text-muted-foreground hidden shrink-0 text-xs @md/page:block",
                            "{kind_word_of(event.kind)}"
                        }
                    }
                }
            }
        }
    }
}

/// The next fourteen days. The arrow keys move between them, and the day picked shows its
/// agenda below.
#[component]
pub fn DayStrip(
    #[props(!optional)] day_index: Option<usize>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_select: EventHandler<usize>,
) -> Element {
    let title_id = use_id();
    let scope = format!("section[aria-labelledby=\"{title_id}\"]");
    let mut focus_index = use_signal(|| None::<usize>);
    let held = focus_index().or(day_index);
    let owner = held.unwrap_or(0);
    // The focused day is the one the keys start from: the group itself never takes the focus.
    let walk = move |event: KeyboardEvent| {
        let current = *focus_index.peek();
        let Some(current) = current else {
            return;
        };
        let key = event.key().to_string();
        let next = roving_target_of(&key, current, STRIP.len());
        let Some(next) = next else {
            return;
        };
        if next == current {
            return;
        }
        event.prevent_default();
        let selector = format!("[data-day=\"{next}\"]");
        focus_in(&scope, &selector);
    };
    rsx! {
        section {
            "data-section": "calendar",
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex flex-wrap items-center gap-x-4 gap-y-1",
                h2 { id: "{title_id}", class: "mr-auto text-sm font-medium", "Next 14 days" }
                ul { class: "text-muted-foreground flex items-center gap-3 text-xs",
                    for kind in KINDS {
                        li {
                            key: "{kind_word_of(kind)}",
                            class: "flex items-center gap-1.5",
                            span {
                                "aria-hidden": "true",
                                class: cn(&["size-1.5 rounded-full", kind_dot_of(kind)]),
                            }
                            "{kind_word_of(kind)}"
                        }
                    }
                }
            }
            div {
                role: "group",
                "aria-label": "Days. The arrow keys move between them",
                onkeydown: walk,
                class: "grid grid-cols-7 gap-1 @2xl/page:grid-cols-[repeat(14,minmax(0,1fr))]",
                for day in STRIP.iter() {
                    DayCell {
                        key: "{day.index}",
                        day: day.clone(),
                        is_selected: Some(day.index) == day_index,
                        is_pressed: is_day_pressed(pressed, day.index),
                        tab_index: tab_index_of(day.index, owner),
                        on_select,
                        on_focus_day: move |index: usize| focus_index.set(Some(index)),
                    }
                }
            }
            AnimatedSize {
                Agenda { day_index }
            }
        }
    }
}
