//! The events of one day as a list, with a heading that names the day and counts them.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::calendar_time::{Moment, is_today, weekday_month_day};
use super::event_list_row::EventListRow;
use super::types::CalendarEvent;
use super::utils::{agenda_events_for_day, default_start_of, event_count_label_of};

/// An empty day, which offers to plan an event when it can.
#[component]
fn EmptyDay(day: Moment, on_event_create: Option<EventHandler<Moment>>) -> Element {
    let can_create = on_event_create.is_some();
    let create_event = move |_: MouseEvent| {
        let start = default_start_of(day);
        if let Some(on_event_create) = on_event_create {
            on_event_create.call(start);
        }
    };
    rsx! {
        div { class: "hairline-border border-border flex flex-wrap items-center justify-between gap-3 rounded-lg border-dashed px-3 py-3",
            p { class: "text-muted-foreground text-[13px]", "No events on this day" }
            if can_create {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: create_event,
                    PlusIcon {}
                    "New event"
                }
            }
        }
    }
}

fn row_of(
    event: CalendarEvent,
    day: Moment,
    on_event_select: EventHandler<CalendarEvent>,
) -> Element {
    let picked = event.clone();
    let key = event.id.clone();
    rsx! {
        li { key: "{key}",
            EventListRow {
                event,
                day,
                on_click: move |_| on_event_select.call(picked.clone()),
            }
        }
    }
}

/// The events of one day as a list, with a heading that names the day and counts them.
#[component]
pub fn DayEventsPanel(
    day: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
    /// Offers to plan an event when the day is empty.
    on_event_create: Option<EventHandler<Moment>>,
    #[props(default)] class: String,
) -> Element {
    let day_events = agenda_events_for_day(&events, day);
    let has_events = !day_events.is_empty();
    let day_label = weekday_month_day(day);
    let is_today_day = is_today(day);
    let count_label = event_count_label_of(day_events.len());
    let classes = cn(&["flex min-w-0 flex-col gap-2", &class]);
    rsx! {
        section { aria_label: "{day_label}", class: classes,
            header {
                aria_live: "polite",
                class: "flex items-baseline justify-between gap-3 px-2",
                h3 { class: "flex min-w-0 items-baseline gap-2 text-sm font-medium",
                    span { class: "truncate", "{day_label}" }
                    if is_today_day {
                        span { class: "text-primary-ink shrink-0 text-xs font-normal",
                            "Today"
                        }
                    }
                }
                p { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    "{count_label}"
                }
            }
            AnimatedSize {
                if has_events {
                    ul { class: "flex flex-col",
                        for event in day_events {
                            {row_of(event, day, on_event_select)}
                        }
                    }
                }
                if !has_events {
                    EmptyDay { day, on_event_create }
                }
            }
        }
    }
}
