use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::start_timeout;
use ndekoui_dioxus::motion::use_measured_size;
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use super::data::{CALENDARS, NOW, TODAY};
use super::dates::{clock_of, date_of, long_date_of, short_weekday_of};
use super::dom::{capture_pointer, focus_later, is_main_press, is_mouse, place_of};
use super::event_block::{EventBlock, place_style_of};
use super::model::{
    Event, FIRST_HOUR, HOUR_PX, LAST_HOUR, Placed, View, lay_out, minute_at, time_span_of, y_of,
};
use super::store::{Store, act};

const DAY_BUTTON: &str = "group/day flex h-12 min-w-0 cursor-pointer flex-col items-center justify-center gap-0.5 rounded-lg text-xs outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25";

const DATE: &str =
    "grid h-6 min-w-6 place-items-center rounded-full px-1.5 text-[13px] font-medium tabular-nums";

const GHOST: &str = "border-primary bg-primary/10 text-primary-ink pointer-events-none absolute rounded-md border border-dashed px-1.5 py-1 text-xs font-medium tabular-nums";

fn date_tone_of(is_today: bool) -> &'static str {
    if is_today {
        return "bg-primary text-primary-foreground";
    }
    "text-foreground"
}

fn column_tone_of(day: i32) -> &'static str {
    if day == TODAY {
        return "bg-primary/[0.03]";
    }
    ""
}

fn columns_style_of(days: usize) -> String {
    format!("grid-template-columns:repeat({days},minmax(0,1fr))")
}

fn grid_height() -> f64 {
    f64::from(LAST_HOUR - FIRST_HOUR) * HOUR_PX
}

fn finish_drag(store: Store) {
    let mut origin = None;
    act(store, |agenda| origin = agenda.release());
    let is_writing = store.peek().is_writing;
    if is_writing {
        focus_later("[data-event-title]");
    }
    let Some(origin) = origin else {
        return;
    };
    let restore = move |_: &MouseEvent| act(store, |agenda| agenda.restore(origin.clone()));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message(store.peek().message.clone(), options);
}

#[component]
fn DayHeads(store: Store, days: Vec<i32>) -> Element {
    let show_day = move |day: i32| {
        act(store, |agenda| {
            agenda.go_to(day);
            agenda.view = View::Day;
        });
    };
    let columns_style = columns_style_of(days.len());
    rsx! {
        div { class: "flex shrink-0 pe-2 pb-1",
            span { class: "w-14 shrink-0" }
            div { class: "grid min-w-0 flex-1", style: columns_style,
                for day in days {
                    button {
                        key: "{day}",
                        r#type: "button",
                        class: DAY_BUTTON,
                        aria_label: "Show {long_date_of(day)}",
                        "aria-current": (day == TODAY).then_some("date"),
                        onclick: move |_| show_day(day),
                        span { class: "text-muted-foreground", {short_weekday_of(day)} }
                        span { class: cn(&[DATE, date_tone_of(day == TODAY)]), "{date_of(day).day}" }
                    }
                }
            }
        }
    }
}

#[component]
fn Hours() -> Element {
    rsx! {
        div { "aria-hidden": "true", class: "relative w-14 shrink-0",
            for hour in FIRST_HOUR + 1..LAST_HOUR {
                span {
                    key: "{hour}",
                    class: "text-muted-foreground absolute end-2.5 -translate-y-1/2 text-xs tabular-nums",
                    style: "top:{y_of(hour * 60)}px",
                    {clock_of(hour * 60)}
                }
            }
        }
    }
}

#[component]
fn NowLine() -> Element {
    rsx! {
        div { class: "pointer-events-none absolute inset-x-0 z-10 flex -translate-y-1/2 items-center", style: "top:{y_of(NOW):.1}px",
            span { class: "bg-primary -ms-1 size-2 rounded-full" }
            span { class: "bg-primary h-px flex-1" }
            span { class: "sr-only", "Now, {clock_of(NOW)}" }
        }
    }
}

#[component]
fn Ghost(event: Event) -> Element {
    let span = time_span_of(&event);
    let placed = Placed {
        event,
        column: 0,
        columns: 1,
    };
    rsx! {
        div { class: GHOST, style: place_style_of(&placed), "{span}" }
    }
}

#[component]
fn DayColumn(store: Store, day: i32) -> Element {
    let placed = lay_out(&store.read().events_on(day));
    let creating = store.read().creating_on(day);
    let press = move |event: PointerEvent| {
        let can_create = is_main_press(&event) && is_mouse(&event);
        if !can_create {
            return;
        }
        let minute = minute_at(event.element_coordinates().y);
        let (x, y) = place_of(&event);
        act(store, |agenda| agenda.press_empty(day, minute, x, y));
    };
    rsx! {
        div {
            role: "group",
            aria_label: long_date_of(day),
            class: cn(&["relative h-full min-w-0 shadow-[-1px_0_0_var(--border)]", column_tone_of(day)]),
            onpointerdown: press,
            if day == TODAY {
                NowLine {}
            }
            for placed in placed {
                EventBlock { key: "{placed.event.id}", store, placed }
            }
            if let Some(event) = creating {
                Ghost { event }
            }
        }
    }
}

#[component]
pub fn TimeGrid(store: Store) -> Element {
    let measured = use_measured_size();
    let days = store.read().days();
    let count = days.len();
    let is_dragging = store.read().drag.is_some();
    let move_pointer = move |event: PointerEvent| {
        if store.peek().drag.is_none() {
            return;
        }
        let (x, y) = place_of(&event);
        let width = measured.size().map_or(0.0, |size| size.width);
        let day_width = width / count as f64;
        let mut begins = false;
        act(store, |agenda| begins = agenda.drag_to(x, y, day_width));
        if begins {
            capture_pointer(&event);
            focus_later("[data-time-panel]");
        }
    };
    let lift_pointer = move |_: PointerEvent| {
        if store.peek().is_creating() {
            start_timeout(move || finish_drag(store), 0);
            return;
        }
        finish_drag(store);
    };
    let press = move |event: KeyboardEvent| {
        let drops_drag = event.key() == Key::Escape && store.peek().drag.is_some();
        if drops_drag {
            act(store, |agenda| agenda.cancel_drag());
        }
    };
    rsx! {
        div {
            "data-time-panel": "true",
            tabindex: "-1",
            class: "flex min-h-0 min-w-0 flex-1 flex-col outline-none",
            onkeydown: press,
            DayHeads { store, days: days.clone() }
            div { class: "min-h-0 flex-1 overflow-y-auto pe-2",
                div { class: "flex pb-4", style: "height:{grid_height() + 16.0}px",
                    Hours {}
                    div {
                        "data-time-grid": "true",
                        "data-dragging": is_dragging.then_some("true"),
                        class: "relative grid min-w-0 flex-1 select-none data-dragging:cursor-grabbing",
                        style: columns_style_of(count),
                        onresize: move |event| measured.measure(event),
                        onpointermove: move_pointer,
                        onpointerup: lift_pointer,
                        onpointercancel: move |_| act(store, |agenda| agenda.cancel_drag()),
                        div { "aria-hidden": "true", class: "pointer-events-none absolute inset-0",
                            for hour in FIRST_HOUR..LAST_HOUR {
                                span {
                                    key: "{hour}",
                                    class: "bg-border/70 absolute inset-x-0 h-px",
                                    style: "top:{y_of(hour * 60)}px",
                                }
                            }
                        }
                        for day in days {
                            DayColumn { key: "{day}", store, day }
                        }
                    }
                }
            }
        }
    }
}

pub fn calendar_dot_of(calendar: usize) -> String {
    format!("background-color:{}", CALENDARS[calendar].color)
}
