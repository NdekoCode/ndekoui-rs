//! One day on an hour grid, with its spans in a band on top.

use dioxus::prelude::*;

use super::calendar_time::{Moment, is_same_day, weekday_month_day};
use super::event_item::{EventItem, MonthContent, event_click};
use super::time_grid::{
    TimeGridScroller, current_time_line, hour_labels, hours_of_day, positioned_events,
    quarter_slots,
};
use super::types::{CalendarEvent, CalendarView};
use super::use_current_time_indicator::{
    current_time_position_of, is_now_in_view, use_current_minute,
};
use super::utils::{is_multi_day_event, occurs_on_day, position_timed_events};

const DAY_COLUMNS: &str = "grid grid-cols-[3.5rem_minmax(0,1fr)]";

const ALL_DAY_ROW: &str =
    "grid grid-cols-[3.5rem_minmax(0,1fr)] bg-card hairline-b border-border sticky top-0 z-30";

const ALL_DAY_LABEL: &str = "hairline-r border-border text-muted-foreground flex items-end justify-end pe-2 pb-2 text-[10px] @3xl:text-xs";

fn all_day_item(
    event: CalendarEvent,
    current_date: Moment,
    on_event_select: EventHandler<CalendarEvent>,
) -> Element {
    let is_first_day = is_same_day(current_date, event.start);
    let is_last_day = is_same_day(current_date, event.end);
    let on_click = event_click(on_event_select, event.clone());
    let key = format!("spanning-{}", event.id);
    rsx! {
        EventItem {
            key: "{key}",
            on_click,
            event,
            view: CalendarView::Month,
            is_first_day,
            is_last_day,
            content: MonthContent::Title,
        }
    }
}

fn all_day_band(
    current_date: Moment,
    all_day_events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
) -> Element {
    rsx! {
        div { class: ALL_DAY_ROW,
            div { class: ALL_DAY_LABEL, "All day" }
            div { class: "relative p-1",
                for event in all_day_events {
                    {all_day_item(event, current_date, on_event_select)}
                }
            }
        }
    }
}

/// Where the current time line sits, once the page knows the time and only on the day it falls on.
fn day_time_position_of(minute: Option<Moment>, current_date: Moment) -> Option<f64> {
    let now = minute?;
    if !is_now_in_view(now, current_date, CalendarView::Day) {
        return None;
    }
    Some(current_time_position_of(now))
}

/// One day on an hour grid: its spans in a band on top, its timed events
/// placed at their time, and a click on a free quarter hour plans one there.
#[component]
pub fn DayView(
    current_date: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
) -> Element {
    let minute = use_current_minute();
    let label = weekday_month_day(current_date);
    let hours = hours_of_day(current_date);
    let day_events = events
        .into_iter()
        .filter(|event| occurs_on_day(event, current_date))
        .collect::<Vec<CalendarEvent>>();
    let (all_day_events, timed_events): (Vec<CalendarEvent>, Vec<CalendarEvent>) =
        day_events.into_iter().partition(is_multi_day_event);
    let placed = position_timed_events(&timed_events, current_date);
    let show_all_day_section = !all_day_events.is_empty();
    let time_position = day_time_position_of(minute(), current_date);
    rsx! {
        div {
            "data-slot": "day-view",
            class: "hairline-t border-border flex min-h-0 flex-1 flex-col",
            TimeGridScroller { label,
                if show_all_day_section {
                    {all_day_band(current_date, all_day_events, on_event_select)}
                }
                div { class: DAY_COLUMNS,
                    div { class: "hairline-r border-border", {hour_labels(&hours)} }
                    div { class: "relative",
                        {positioned_events(placed, CalendarView::Day, on_event_select)}
                        if let Some(position) = time_position {
                            {current_time_line(position)}
                        }
                        {quarter_slots(current_date, &hours, on_event_create)}
                    }
                }
            }
        }
    }
}
