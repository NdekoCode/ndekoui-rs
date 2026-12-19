//! New event, a month that moves the main calendar, and the calendars that filter it.

use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::event_calendar::parts::calendar_time::Moment;
use crate::components::event_calendar::parts::index::MiniMonth;
use crate::components::event_calendar::parts::types::{
    CalendarEvent, EventColor, EventColorOption,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

const ROW: &str = "flex h-8 w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-md px-2 text-[13px] font-medium transition-colors duration-150 hover:bg-foreground/5";

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);
const FADE_IN: Transition = Transition::tween(0.15, EASE_OUT);
const FADE_OUT: Transition = Transition::tween(0.1, EASE_OUT);

fn exit_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    FADE_OUT
}

/// "Show all" fades in and out; with reduced motion it leaves at once.
fn show_all_fade_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        transition: FADE_IN,
        delay: 0.0,
        exit_transition: exit_transition_of(should_reduce_motion),
        exit_delay: 0.0,
    }
}

/// The checkbox takes the colour of its calendar instead of the brand fill.
fn calendar_tint_of(color: EventColor) -> String {
    format!("--primary:var(--{})", color.token())
}

fn is_calendar_shown(hidden_colors: &[EventColor], color: EventColor) -> bool {
    !hidden_colors.contains(&color)
}

/// One calendar: a checkbox in its colour and its name.
#[component]
fn CalendarRow(
    calendar: &'static EventColorOption,
    is_shown: bool,
    on_toggle: EventHandler<EventColor>,
) -> Element {
    let color = calendar.value;
    rsx! {
        li {
            label { class: ROW,
                Checkbox {
                    checked: is_shown,
                    on_checked_change: move |_: bool| on_toggle.call(color),
                    style: calendar_tint_of(color),
                }
                span { class: "min-w-0 flex-1 truncate", {calendar.label} }
            }
        }
    }
}

fn calendar_row_of(
    calendar: &'static EventColorOption,
    hidden_colors: &[EventColor],
    on_toggle: EventHandler<EventColor>,
) -> Element {
    let token = calendar.value.token();
    let is_shown = is_calendar_shown(hidden_colors, calendar.value);
    rsx! {
        CalendarRow {
            key: "{token}",
            calendar,
            is_shown,
            on_toggle,
        }
    }
}

/// The calendars that filter the events, and "Show all" while one is hidden.
#[component]
fn CalendarList(
    calendars: &'static [EventColorOption],
    hidden_colors: Vec<EventColor>,
    on_toggle: EventHandler<EventColor>,
    on_show_all: EventHandler<()>,
) -> Element {
    let heading_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let has_hidden = !hidden_colors.is_empty();
    let fade = show_all_fade_of(should_reduce_motion());
    let show_all = use_presence(has_hidden, fade);
    rsx! {
        section { "aria-labelledby": "{heading_id}", class: "flex flex-col gap-1",
            div { class: "flex h-7 items-center justify-between gap-2 ps-2",
                h2 {
                    id: "{heading_id}",
                    class: "text-muted-foreground text-xs font-medium",
                    "My calendars"
                }
                if show_all.is_mounted() {
                    div {
                        style: show_all.style(),
                        "data-ndekoui-presence": show_all.mark(),
                        onmounted: move |event| show_all.on_mounted(event),
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_show_all.call(()),
                            "Show all"
                        }
                    }
                }
            }
            ul { class: "flex flex-col gap-px",
                for calendar in calendars.iter() {
                    {calendar_row_of(calendar, &hidden_colors, on_toggle)}
                }
            }
        }
    }
}

/// New event, a month that moves the main calendar, and the calendars that filter it.
#[component]
pub fn CalendarSidebar(
    events: Vec<CalendarEvent>,
    date: Moment,
    shown_month: CalendarDate,
    on_shown_month_change: EventHandler<CalendarDate>,
    on_pick_day: EventHandler<Moment>,
    calendars: &'static [EventColorOption],
    hidden_colors: Vec<EventColor>,
    on_toggle_calendar: EventHandler<EventColor>,
    on_show_all_calendars: EventHandler<()>,
    on_create: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-5",
            Button {
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| on_create.call(()),
                PlusIcon {}
                "New event"
            }
            MiniMonth {
                events,
                selected: date,
                on_select: on_pick_day,
                month: shown_month,
                on_month_change: on_shown_month_change,
                class: "mx-auto",
            }
            CalendarList {
                calendars,
                hidden_colors,
                on_toggle: on_toggle_calendar,
                on_show_all: on_show_all_calendars,
            }
        }
    }
}
