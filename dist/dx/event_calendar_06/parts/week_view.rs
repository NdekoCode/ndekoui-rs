//! Seven days on an hour grid, with the spans of the week in a band on top.

use dioxus::prelude::*;

use super::calendar_time::{
    Moment, day_number, is_same_day, is_today, long_month_day, short_weekday_name,
    weekday_month_day,
};
use super::event_item::{EventItem, MonthContent, event_click};
use super::navigation::week_days_of;
use super::time_grid::{
    TimeGridScroller, current_time_line, hour_labels, hours_of_day, positioned_events,
    quarter_slots,
};
use super::types::{CalendarEvent, CalendarView};
use super::use_current_time_indicator::{
    current_time_position_of, is_now_in_view, use_current_minute,
};
use super::utils::{
    aria_current_date_of, flag_of, is_multi_day_event, occurs_on_day, position_timed_events,
};

/// An hour gutter, then seven days that keep a readable width by scrolling sideways on a phone.
const WEEK_COLUMNS: &str = "grid grid-cols-[3.5rem_repeat(7,minmax(0,1fr))]";

const STICKY_GUTTER: &str = "bg-card sticky left-0 z-20";

const ALL_DAY_ROW: &str =
    "grid grid-cols-[3.5rem_repeat(7,minmax(0,1fr))] hairline-t border-border";

const ALL_DAY_LABEL: &str = "bg-card sticky left-0 z-20 hairline-r border-border text-muted-foreground flex items-end justify-end pe-2 pb-2 text-[10px] @3xl:text-xs";

const HOUR_GUTTER: &str = "bg-card sticky left-0 z-20 hairline-r border-border";

const DAY_NUMBER: &str = "inline-flex size-6 items-center justify-center rounded-full text-[13px] tabular-nums group-data-today/day:bg-primary group-data-today/day:font-medium group-data-today/day:text-primary-foreground";

fn day_heading_content(day: Moment) -> Element {
    let weekday = short_weekday_name(day);
    let number = day_number(day);
    rsx! {
        span { class: "text-muted-foreground text-xs", "{weekday}" }
        span { class: DAY_NUMBER, "{number}" }
    }
}

fn day_heading(day: Moment, on_day_select: Option<EventHandler<Moment>>) -> Element {
    let is_today_column = is_today(day);
    let today = flag_of(is_today_column);
    let key = day.to_string();
    let Some(on_day_select) = on_day_select else {
        return rsx! {
            div {
                key: "{key}",
                class: "group/day flex items-center justify-center gap-1.5 py-2",
                "data-today": today,
                {day_heading_content(day)}
            }
        };
    };
    let label = weekday_month_day(day);
    rsx! {
        div { key: "{key}", class: "flex justify-center py-1.5",
            button {
                r#type: "button",
                class: "group/day hover:bg-foreground/5 focus-visible:ring-ring/25 flex cursor-pointer items-center gap-1.5 rounded-md px-1.5 py-0.5 transition-colors duration-150 outline-none focus-visible:ring-[3px]",
                "data-today": today,
                aria_label: label,
                aria_current: aria_current_date_of(is_today_column),
                onclick: move |_| on_day_select.call(day),
                {day_heading_content(day)}
            }
        }
    }
}

/// Whether a span shows its title on this day: where it starts, or on the
/// first day of the week when it started before.
fn shows_title_on(
    event: &CalendarEvent,
    day: Moment,
    is_first_column: bool,
    week_start: Moment,
) -> bool {
    let is_first_day = is_same_day(day, event.start);
    let starts_before_week = event.start < week_start;
    let is_first_visible_day = is_first_column && starts_before_week;
    is_first_day || is_first_visible_day
}

/// A span in the all-day band. Past its first shown day it keeps its bar
/// but hides its title, and leaves the tab order.
fn all_day_item(
    event: CalendarEvent,
    day: Moment,
    shows_title: bool,
    on_event_select: EventHandler<CalendarEvent>,
) -> Element {
    let is_first_day = is_same_day(day, event.start);
    let is_last_day = is_same_day(day, event.end);
    let on_click = event_click(on_event_select, event.clone());
    let key = format!("spanning-{}", event.id);
    if shows_title {
        return rsx! {
            EventItem {
                key: "{key}",
                on_click,
                event,
                view: CalendarView::Month,
                is_first_day,
                is_last_day,
                content: MonthContent::Title,
            }
        };
    }
    rsx! {
        EventItem {
            key: "{key}",
            on_click,
            event,
            view: CalendarView::Month,
            tab_index: -1,
            is_first_day,
            is_last_day,
            content: MonthContent::HiddenTitle,
        }
    }
}

fn all_day_cell(
    day: Moment,
    is_first_column: bool,
    week_start: Moment,
    events: &[CalendarEvent],
    on_event_select: EventHandler<CalendarEvent>,
) -> Element {
    let day_events = events
        .iter()
        .filter(|event| occurs_on_day(event, day))
        .cloned()
        .collect::<Vec<CalendarEvent>>();
    let shows_title_flags = day_events
        .iter()
        .map(|event| shows_title_on(event, day, is_first_column, week_start))
        .collect::<Vec<bool>>();
    let key = day.to_string();
    rsx! {
        div {
            key: "{key}",
            class: "hairline-r border-border relative p-1 last:border-r-0",
            for (index, event) in day_events.into_iter().enumerate() {
                {all_day_item(event, day, shows_title_flags[index], on_event_select)}
            }
        }
    }
}

/// Where the current time line of a day column sits: once the page knows
/// the time, and only in today's column of the week on screen.
fn week_time_position_of(minute: Option<Moment>, current_date: Moment, day: Moment) -> Option<f64> {
    let now = minute?;
    if !is_today(day) {
        return None;
    }
    if !is_now_in_view(now, current_date, CalendarView::Week) {
        return None;
    }
    Some(current_time_position_of(now))
}

/// What the columns of the week need to draw themselves.
#[derive(Clone, Copy)]
struct WeekContext {
    current_date: Moment,
    minute: Option<Moment>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
}

fn day_column(
    day: Moment,
    hours: &[Moment],
    events: &[CalendarEvent],
    context: WeekContext,
) -> Element {
    let is_today_column = is_today(day);
    let timed_events = events
        .iter()
        .filter(|event| !is_multi_day_event(event))
        .filter(|event| occurs_on_day(event, day))
        .cloned()
        .collect::<Vec<CalendarEvent>>();
    let placed = position_timed_events(&timed_events, day);
    let time_position = week_time_position_of(context.minute, context.current_date, day);
    let key = day.to_string();
    rsx! {
        div {
            key: "{key}",
            class: "hairline-r border-border data-today:bg-primary/[0.025] relative last:border-r-0",
            "data-today": flag_of(is_today_column),
            {positioned_events(placed, CalendarView::Week, context.on_event_select)}
            if let Some(position) = time_position {
                {current_time_line(position)}
            }
            {quarter_slots(day, hours, context.on_event_create)}
        }
    }
}

/// Seven days on an hour grid: the spans of the week in a band on top, the
/// timed events placed at their time, and a click on a free quarter hour
/// plans one there.
#[component]
pub fn WeekView(
    current_date: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
    /// Opens a day from its heading. Without it the headings are plain text.
    on_day_select: Option<EventHandler<Moment>>,
) -> Element {
    let minute = use_current_minute();
    let days = week_days_of(current_date);
    let week_start = days[0];
    let label = format!("Week of {}", long_month_day(week_start));
    let hours = hours_of_day(current_date);
    let all_day_events = events
        .iter()
        .filter(|event| is_multi_day_event(event))
        .filter(|event| days.iter().any(|day| occurs_on_day(event, *day)))
        .cloned()
        .collect::<Vec<CalendarEvent>>();
    let show_all_day_section = !all_day_events.is_empty();
    let context = WeekContext {
        current_date,
        minute: minute(),
        on_event_select,
        on_event_create,
    };
    rsx! {
        div { "data-slot": "week-view", class: "flex min-h-0 flex-1 flex-col",
            TimeGridScroller { label,
                div { class: "min-w-[42rem] @3xl:min-w-0",
                    div { class: "bg-card hairline-b border-border sticky top-0 z-30",
                        div { class: WEEK_COLUMNS,
                            div { class: STICKY_GUTTER }
                            for day in days.iter().copied() {
                                {day_heading(day, on_day_select)}
                            }
                        }
                        if show_all_day_section {
                            div { class: ALL_DAY_ROW,
                                div { class: ALL_DAY_LABEL, "All day" }
                                for (day_index, day) in days.iter().copied().enumerate() {
                                    {all_day_cell(day, day_index == 0, week_start, &all_day_events, on_event_select)}
                                }
                            }
                        }
                    }
                    div { class: WEEK_COLUMNS,
                        div { class: HOUR_GUTTER, {hour_labels(&hours)} }
                        for day in days.iter().copied() {
                            {day_column(day, &hours, &events, context)}
                        }
                    }
                }
            }
        }
    }
}
