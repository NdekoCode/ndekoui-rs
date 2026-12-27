use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CalendarCheckIcon, ChevronLeftIcon, ChevronRightIcon, PlusIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::{CALENDARS, NOW, TODAY};
use super::dates::{date_of, long_date_of, month_cells, month_title_of};
use super::dom::focus_later;
use super::model::time_span_of;
use super::store::{Store, act};
use super::time_grid::calendar_dot_of;

const CELL: &str = "relative grid aspect-square cursor-pointer place-items-center rounded-md text-xs tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

const INITIALS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

fn cell_tone_of(is_chosen: bool, is_today: bool, is_outside: bool) -> &'static str {
    match (is_chosen, is_today, is_outside) {
        (true, _, _) => "bg-primary text-primary-foreground font-medium",
        (false, true, _) => "bg-primary/10 text-primary-ink font-medium",
        (false, false, true) => "text-muted-foreground hover:bg-foreground/[0.04]",
        (false, false, false) => "hover:bg-foreground/[0.05]",
    }
}

fn show_day(store: Store, day: i32) {
    act(store, |agenda| agenda.go_to(day));
    focus_later("[data-sheet-open=\"calendars\"]");
}

pub fn start_event(store: Store) {
    act(store, |agenda| agenda.start_new());
    focus_later("[data-event-title]");
}

#[component]
fn MiniMonth(store: Store) -> Element {
    let agenda = store.read();
    let month = agenda.month;
    let shown_month = date_of(month).month;
    rsx! {
        section { aria_label: "Pick a day", class: "flex flex-col gap-1.5",
            div { class: "flex h-7 items-center justify-between ps-1.5",
                h2 { class: "text-[13px] font-medium", {month_title_of(month)} }
                div { class: "flex",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Previous month",
                        onclick: move |_| act(store, |agenda| agenda.step_month(false)),
                        ChevronLeftIcon {}
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Next month",
                        onclick: move |_| act(store, |agenda| agenda.step_month(true)),
                        ChevronRightIcon {}
                    }
                }
            }
            div { class: "grid grid-cols-7 gap-px",
                for (index, initial) in INITIALS.iter().enumerate() {
                    span { key: "head-{index}", "aria-hidden": "true", class: "text-muted-foreground grid h-6 place-items-center text-xs", "{initial}" }
                }
                for day in month_cells(month) {
                    button {
                        key: "{day}",
                        r#type: "button",
                        aria_label: long_date_of(day),
                        "aria-pressed": "{day == agenda.day}",
                        class: cn(&[CELL, cell_tone_of(day == agenda.day, day == TODAY, date_of(day).month != shown_month)]),
                        onclick: move |_| show_day(store, day),
                        "{date_of(day).day}"
                        if agenda.has_events_on(day) {
                            span { class: "absolute bottom-1 size-1 rounded-full bg-current opacity-50" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Calendars(store: Store) -> Element {
    let agenda = store.read();
    rsx! {
        section { aria_label: "Calendars", class: "flex flex-col gap-1",
            h2 { class: "text-muted-foreground px-1.5 text-xs font-medium", "Calendars" }
            for (index, calendar) in CALENDARS.iter().enumerate() {
                label {
                    key: "{calendar.name}",
                    class: "hover:bg-foreground/[0.04] flex h-8 cursor-pointer items-center gap-2.5 rounded-md px-1.5 text-[13px] transition-colors duration-150",
                    Checkbox {
                        checked: agenda.shown[index],
                        aria_label: "Show {calendar.name}",
                        on_checked_change: move |_: bool| act(store, |agenda| agenda.toggle_calendar(index)),
                    }
                    span { "aria-hidden": "true", class: "size-2 shrink-0 rounded-full", style: calendar_dot_of(index) }
                    span { class: "min-w-0 flex-1 truncate", "{calendar.name}" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{agenda.count_in(index)}" }
                }
            }
        }
    }
}

#[component]
fn UpNext(store: Store) -> Element {
    let today = store.read().events_on(TODAY);
    let left: Vec<_> = today.into_iter().filter(|event| event.end > NOW).collect();
    let count = count_of(left.len(), "event", None);
    rsx! {
        section { class: "bg-card hairline-ring ring-border flex flex-col gap-1 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            h2 { class: "text-muted-foreground text-xs", "Left today, {count}" }
            if let Some(event) = left.first() {
                p { class: "truncate text-[13px] font-medium", "{event.title}" }
                p { class: "text-muted-foreground text-xs tabular-nums", {time_span_of(event)} }
            } else {
                p { class: "text-[13px]", "Nothing more. The rest of the day is yours." }
            }
        }
    }
}

#[component]
pub fn Sidebar(store: Store) -> Element {
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col gap-5 overflow-y-auto",
            div { class: "flex h-8 shrink-0 items-center gap-2 px-1.5",
                CalendarCheckIcon { class: "text-primary-ink size-4.5" }
                span { class: "text-sm font-semibold", "Daybook" }
            }
            Button { class: "w-full shrink-0", onclick: move |_| start_event(store),
                PlusIcon {}
                "New event"
            }
            MiniMonth { store }
            Calendars { store }
            UpNext { store }
        }
    }
}
