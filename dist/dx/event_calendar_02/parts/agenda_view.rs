//! The next thirty days as a list grouped by day.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::CalendarIcon;

use super::calendar_time::{
    Moment, add_days, day_number, day_of, is_today, short_month_name, short_weekday_name,
    weekday_month_day,
};
use super::constants::AGENDA_DAYS_TO_SHOW;
use super::event_list_row::EventListRow;
use super::navigation::day_key_of;
use super::types::CalendarEvent;
use super::utils::{agenda_events_for_day, flag_of};

/// A day of the agenda with its events.
#[derive(Clone, PartialEq)]
struct AgendaDay {
    day: Moment,
    events: Vec<CalendarEvent>,
}

fn agenda_days_of(current_date: Moment, events: &[CalendarEvent]) -> Vec<AgendaDay> {
    (0..AGENDA_DAYS_TO_SHOW)
        .map(|index| add_days(current_date, index))
        .map(|day| AgendaDay {
            day,
            events: agenda_events_for_day(events, day),
        })
        .filter(|agenda_day| !agenda_day.events.is_empty())
        .collect()
}

fn agenda_day_label_of(day: Moment) -> String {
    let date = weekday_month_day(day);
    if is_today(day) {
        return format!("Today, {date}");
    }
    date
}

fn shows_month_of(agenda_days: &[AgendaDay], index: usize) -> bool {
    if index == 0 {
        return true;
    }
    let previous_day = day_of(agenda_days[index - 1].day);
    let day = day_of(agenda_days[index].day);
    !previous_day.is_same_month(day)
}

fn agenda_empty_state() -> Element {
    rsx! {
        div { class: "flex flex-col items-center justify-center gap-1 px-4 py-20 text-center",
            span { class: "keycap-3d text-muted-foreground mb-2 flex size-10 items-center justify-center rounded-lg",
                CalendarIcon { class: "size-5" }
            }
            h3 { class: "text-sm font-medium", "No events in these {AGENDA_DAYS_TO_SHOW} days" }
            p { class: "text-muted-foreground text-[13px]", "Pick New event to plan one." }
        }
    }
}

fn agenda_date(day: Moment, shows_month: bool) -> Element {
    let today = flag_of(is_today(day));
    let weekday = short_weekday_name(day);
    let number = day_number(day);
    let month = short_month_name(day);
    rsx! {
        div {
            aria_hidden: "true",
            class: "group/date flex flex-col items-center pt-1.5 leading-none",
            "data-today": today,
            span { class: "text-muted-foreground group-data-today/date:text-primary-ink text-xs",
                "{weekday}"
            }
            span { class: "group-data-today/date:text-primary-ink mt-1 text-lg font-semibold tabular-nums",
                "{number}"
            }
            if shows_month {
                span { class: "text-muted-foreground mt-1 text-[11px]", "{month}" }
            }
        }
    }
}

fn agenda_row(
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

fn agenda_group(
    agenda_days: &[AgendaDay],
    index: usize,
    on_event_select: EventHandler<CalendarEvent>,
) -> Element {
    let agenda_day = agenda_days[index].clone();
    let day = agenda_day.day;
    let shows_month = shows_month_of(agenda_days, index);
    let label = agenda_day_label_of(day);
    let key = day_key_of(day);
    rsx! {
        li {
            key: "{key}",
            class: "grid grid-cols-[3rem_minmax(0,1fr)] gap-1 @2xl:grid-cols-[3.5rem_minmax(0,1fr)] @2xl:gap-2",
            {agenda_date(day, shows_month)}
            ul { class: "flex flex-col", aria_label: "{label}",
                for event in agenda_day.events {
                    {agenda_row(event, day, on_event_select)}
                }
            }
        }
    }
}

/// The days from the current date on, each listing its events.
#[component]
pub fn AgendaView(
    current_date: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
) -> Element {
    let agenda_days = agenda_days_of(current_date, &events);
    let has_events = !agenda_days.is_empty();
    rsx! {
        div {
            "data-slot": "agenda-view",
            class: "hairline-t border-border max-h-(--calendar-scroll-height) min-h-0 flex-1 overflow-y-auto",
            if !has_events {
                {agenda_empty_state()}
            }
            if has_events {
                ol { class: "flex flex-col gap-4 p-2 @2xl:p-3",
                    for index in 0..agenda_days.len() {
                        {agenda_group(&agenda_days, index, on_event_select)}
                    }
                }
            }
        }
    }
}
