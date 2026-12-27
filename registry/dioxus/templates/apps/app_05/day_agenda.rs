use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::MapPinIcon;

use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverTrigger};

use super::data::{CALENDARS, TODAY};
use super::dates::{clock_of, date_of, long_date_of, short_weekday_of};
use super::event_details::EventDetails;
use super::model::Event;
use super::store::{Store, act};

const STRIP_DAY: &str = "relative flex h-14 min-w-0 cursor-pointer flex-col items-center justify-center gap-0.5 rounded-xl text-xs outline-none transition-[background-color,scale] duration-150 active:scale-[0.97] motion-reduce:active:scale-100 focus-visible:ring-[3px] focus-visible:ring-ring/40";

const ROW: &str = "hover:bg-foreground/[0.04] data-popup-open:bg-foreground/[0.05] flex min-h-14 w-full cursor-pointer items-stretch gap-3 rounded-xl px-2 py-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/40";

const DAYS_AHEAD: i32 = 7;

fn strip_tone_of(is_chosen: bool, is_today: bool) -> &'static str {
    match (is_chosen, is_today) {
        (true, _) => "bg-primary text-primary-foreground",
        (false, true) => "text-primary-ink bg-primary/10",
        (false, false) => "hover:bg-foreground/[0.05]",
    }
}

fn heading_of(day: i32) -> String {
    let date = long_date_of(day);
    match day - TODAY {
        0 => format!("Today, {date}"),
        1 => format!("Tomorrow, {date}"),
        _ => date,
    }
}

#[component]
fn AgendaRow(store: Store, event: Event) -> Element {
    let id = event.id;
    let is_open = store.read().open == Some(id);
    let color = CALENDARS[event.calendar].color;
    let change = move |(is_open, _): (bool, OpenChangeReason)| {
        act(store, |agenda| agenda.set_open(id, is_open));
    };
    rsx! {
        li {
            Popover { open: is_open, on_open_change: change,
                PopoverTrigger { class: ROW,
                    span { class: "text-muted-foreground flex w-10 shrink-0 flex-col text-xs leading-5 tabular-nums",
                        span { class: "text-foreground", {clock_of(event.start)} }
                        span { {clock_of(event.end)} }
                    }
                    span { "aria-hidden": "true", class: "w-1 shrink-0 rounded-full", style: "background-color:{color}" }
                    span { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "truncate text-sm font-medium", "{event.title}" }
                        if !event.place.is_empty() {
                            span { class: "text-muted-foreground flex min-w-0 items-center gap-1 text-xs leading-5",
                                MapPinIcon { class: "size-3 shrink-0" }
                                span { class: "truncate", "{event.place}" }
                            }
                        }
                    }
                }
                EventDetails { store, event }
            }
        }
    }
}

#[component]
fn AgendaDay(store: Store, day: i32) -> Element {
    let events = store.read().events_on(day);
    rsx! {
        section { class: "flex flex-col gap-0.5",
            h2 { class: "bg-background text-muted-foreground sticky top-0 z-10 px-2 py-1.5 text-xs font-medium", {heading_of(day)} }
            if events.is_empty() {
                p { class: "text-muted-foreground px-2 py-2 text-[13px]", "Nothing planned." }
            } else {
                ul { class: "flex flex-col",
                    for event in events {
                        AgendaRow { key: "{event.id}", store, event }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DayAgenda(store: Store) -> Element {
    let agenda = store.read();
    let first = agenda.day;
    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col",
            div { role: "group", aria_label: "Days of this week", class: "grid shrink-0 grid-cols-7 gap-0.5 px-2 pb-2",
                for day in agenda.week() {
                    button {
                        key: "{day}",
                        r#type: "button",
                        aria_label: long_date_of(day),
                        "aria-pressed": "{day == first}",
                        class: cn(&[STRIP_DAY, strip_tone_of(day == first, day == TODAY)]),
                        onclick: move |_| act(store, |agenda| agenda.go_to(day)),
                        span { {short_weekday_of(day)} }
                        span { class: "text-[15px] font-medium tabular-nums", "{date_of(day).day}" }
                        if agenda.has_events_on(day) {
                            span { class: "absolute bottom-1 size-1 rounded-full bg-current opacity-60" }
                        }
                    }
                }
            }
            div { class: "flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-2 pb-6",
                for day in first..first + DAYS_AHEAD {
                    AgendaDay { key: "{day}", store, day }
                }
            }
        }
    }
}
