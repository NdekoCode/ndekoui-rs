//! The rules that label events and place them on days and hours.

use std::collections::HashMap;

use super::calendar_time::{
    HOUR_MS, MINUTE_MS, Moment, at_time, compact_clock_label, day_of, hours_of, is_same_day,
    is_today, minutes_of, now, start_of_day,
};
use super::constants::{DEFAULT_START_HOUR, START_HOUR, WEEK_CELLS_HEIGHT};
use super::types::{CalendarEvent, EventColor};

const LAST_START_HOUR: i64 = 23;
const QUARTER_MINUTES: i64 = 15;

pub fn time_range_label_of(start: Moment, end: Moment) -> String {
    let start_label = compact_clock_label(start);
    let end_label = compact_clock_label(end);
    format!("{start_label} – {end_label}")
}

/// When the event runs on this day: its hours, its start, its end, or the whole day.
pub fn time_label_on_day(event: &CalendarEvent, day: Moment) -> String {
    let starts_that_day = is_same_day(day, event.start);
    let ends_that_day = is_same_day(day, event.end);
    let is_within_day = starts_that_day && ends_that_day;
    if event.all_day {
        return "All day".to_string();
    }
    if is_within_day {
        return time_range_label_of(event.start, event.end);
    }
    if starts_that_day {
        let start_label = compact_clock_label(event.start);
        return format!("From {start_label}");
    }
    if ends_that_day {
        let end_label = compact_clock_label(event.end);
        return format!("Until {end_label}");
    }
    "All day".to_string()
}

pub fn aria_current_date_of(is_current_day: bool) -> Option<&'static str> {
    if is_current_day {
        return Some("date");
    }
    None
}

/// `"true"` for a data attribute that is set, none otherwise.
pub fn flag_of(is_set: bool) -> Option<&'static str> {
    if is_set {
        return Some("true");
    }
    None
}

pub fn event_count_label_of(count: usize) -> String {
    match count {
        0 => "No events".to_string(),
        1 => "1 event".to_string(),
        _ => format!("{count} events"),
    }
}

/// How many events touch each day, keyed by `yyyy-MM-dd`.
pub fn event_day_counts_of(events: &[CalendarEvent]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for event in events {
        let first_day = day_of(event.start);
        let last_day = day_of(event.end);
        if first_day > last_day {
            continue;
        }
        let mut day = first_day;
        while day <= last_day {
            let key = day.iso_string();
            let count = counts.entry(key).or_insert(0);
            *count += 1;
            day = day.add_days(1);
        }
    }
    counts
}

fn next_full_hour_of(time: Moment) -> i64 {
    let next_hour = hours_of(time) + 1;
    next_hour.min(LAST_START_HOUR)
}

/// Where a new event starts on a day: the next full hour today, the morning on any other day.
pub fn default_start_of(day: Moment) -> Moment {
    let mut hour = DEFAULT_START_HOUR;
    if is_today(day) {
        hour = next_full_hour_of(now());
    }
    at_time(day_of(day), hour, 0)
}

pub fn snap_to_quarter_hour(time: Moment) -> Moment {
    let minutes = minutes_of(time);
    let remainder = minutes % QUARTER_MINUTES;
    let hour_start = at_time(day_of(time), hours_of(time), 0);
    if remainder == 0 {
        return time;
    }
    let is_closer_to_previous = remainder * 2 < QUARTER_MINUTES;
    if is_closer_to_previous {
        let snapped_minutes = minutes - remainder;
        return hour_start + snapped_minutes * MINUTE_MS;
    }
    let snapped_minutes = minutes + QUARTER_MINUTES - remainder;
    hour_start + snapped_minutes * MINUTE_MS
}

/// The `--chip` colour of an event block, always a theme token.
pub fn event_chip_style(color: EventColor) -> String {
    let token = color.token();
    format!("--chip:var(--{token})")
}

pub fn border_radius_classes(is_first_day: bool, is_last_day: bool) -> &'static str {
    let is_single_day = is_first_day && is_last_day;
    if is_single_day {
        return "rounded-sm";
    }
    if is_first_day {
        return "rounded-s-sm rounded-e-none";
    }
    if is_last_day {
        return "rounded-e-sm rounded-s-none";
    }
    "rounded-none"
}

pub fn is_multi_day_event(event: &CalendarEvent) -> bool {
    let is_spanning_days = !is_same_day(event.start, event.end);
    event.all_day || is_spanning_days
}

/// Whether the event starts, ends or runs through this day.
pub fn occurs_on_day(event: &CalendarEvent, day: Moment) -> bool {
    let starts_that_day = is_same_day(day, event.start);
    let ends_that_day = is_same_day(day, event.end);
    let is_after_start = day > event.start;
    let is_before_end = day < event.end;
    let runs_through_day = is_after_start && is_before_end;
    starts_that_day || ends_that_day || runs_through_day
}

fn by_start(first: &CalendarEvent, second: &CalendarEvent) -> std::cmp::Ordering {
    first.start.cmp(&second.start)
}

pub fn events_for_day(events: &[CalendarEvent], day: Moment) -> Vec<CalendarEvent> {
    let mut starting_that_day = events
        .iter()
        .filter(|event| is_same_day(day, event.start))
        .cloned()
        .collect::<Vec<CalendarEvent>>();
    starting_that_day.sort_by(by_start);
    starting_that_day
}

/// Multi-day events first, then by start time.
pub fn sort_events(events: &[CalendarEvent]) -> Vec<CalendarEvent> {
    let mut sorted = events.to_vec();
    sorted.sort_by(|first, second| {
        let first_is_multi_day = is_multi_day_event(first);
        let second_is_multi_day = is_multi_day_event(second);
        if first_is_multi_day == second_is_multi_day {
            return by_start(first, second);
        }
        if first_is_multi_day {
            return std::cmp::Ordering::Less;
        }
        std::cmp::Ordering::Greater
    });
    sorted
}

fn covers_without_starting(event: &CalendarEvent, day: Moment) -> bool {
    if !is_multi_day_event(event) {
        return false;
    }
    let starts_that_day = is_same_day(day, event.start);
    if starts_that_day {
        return false;
    }
    occurs_on_day(event, day)
}

/// Multi-day events that cover this day without starting on it.
pub fn spanning_events_for_day(events: &[CalendarEvent], day: Moment) -> Vec<CalendarEvent> {
    events
        .iter()
        .filter(|event| covers_without_starting(event, day))
        .cloned()
        .collect()
}

pub fn all_events_for_day(events: &[CalendarEvent], day: Moment) -> Vec<CalendarEvent> {
    events
        .iter()
        .filter(|event| occurs_on_day(event, day))
        .cloned()
        .collect()
}

pub fn agenda_events_for_day(events: &[CalendarEvent], day: Moment) -> Vec<CalendarEvent> {
    let mut day_events = all_events_for_day(events, day);
    day_events.sort_by(by_start);
    day_events
}

fn duration_minutes_of(event: &CalendarEvent) -> i64 {
    let duration = event.end - event.start;
    duration / MINUTE_MS
}

fn by_start_then_longest(first: &CalendarEvent, second: &CalendarEvent) -> std::cmp::Ordering {
    let start_order = by_start(first, second);
    if start_order != std::cmp::Ordering::Equal {
        return start_order;
    }
    let first_duration = duration_minutes_of(first);
    let second_duration = duration_minutes_of(second);
    second_duration.cmp(&first_duration)
}

fn hour_of(time: Moment) -> f64 {
    let hours = hours_of(time) as f64;
    let minutes = minutes_of(time) as f64;
    hours + minutes / 60.0
}

/// An event placed on the hour grid, in pixels and fractions of the column.
#[derive(Clone, Debug, PartialEq)]
pub struct PositionedEvent {
    pub event: CalendarEvent,
    pub top: f64,
    pub height: f64,
    pub left: f64,
    pub width: f64,
    pub z_index: usize,
}

fn overlaps(first: (Moment, Moment), second: (Moment, Moment)) -> bool {
    let starts_before_end = first.0 < second.1;
    let ends_after_start = second.0 < first.1;
    starts_before_end && ends_after_start
}

fn first_free_column(columns: &[Vec<(Moment, Moment)>], interval: (Moment, Moment)) -> usize {
    let mut column_index = 0;
    while column_index < columns.len() {
        let column = &columns[column_index];
        let is_taken = column.iter().any(|placed| overlaps(interval, *placed));
        if !is_taken {
            return column_index;
        }
        column_index += 1;
    }
    column_index
}

fn width_of_column(column_index: usize) -> f64 {
    if column_index == 0 {
        return 1.0;
    }
    0.9
}

/// Places the timed events of one day on the hour grid. Overlapping events move to the next
/// column, indented by 10% and drawn above the previous one.
pub fn position_timed_events(events: &[CalendarEvent], day: Moment) -> Vec<PositionedEvent> {
    let day_start = start_of_day(day);
    let day_end = day_start + 24 * HOUR_MS;
    let mut columns: Vec<Vec<(Moment, Moment)>> = Vec::new();
    let mut sorted_events = events.to_vec();
    sorted_events.sort_by(by_start_then_longest);
    let mut positioned = Vec::new();
    for event in sorted_events {
        let mut visible_start = day_start;
        if is_same_day(day, event.start) {
            visible_start = event.start;
        }
        let mut visible_end = day_end;
        if is_same_day(day, event.end) {
            visible_end = event.end;
        }
        let start_hour = hour_of(visible_start);
        let end_hour = hour_of(visible_end);
        let column_index = first_free_column(&columns, (visible_start, visible_end));
        if column_index == columns.len() {
            columns.push(Vec::new());
        }
        columns[column_index].push((event.start, event.end));
        let top = (start_hour - START_HOUR as f64) * WEEK_CELLS_HEIGHT;
        let height = (end_hour - start_hour) * WEEK_CELLS_HEIGHT;
        let left = column_index as f64 * 0.1;
        let width = width_of_column(column_index);
        positioned.push(PositionedEvent {
            event,
            top,
            height,
            left,
            width,
            z_index: 10 + column_index,
        });
    }
    positioned
}
