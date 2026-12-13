//! One day on an hour grid, with its spans in a band on top.

use leptos::prelude::*;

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

fn all_day_band(
    current_date: Moment,
    all_day_events: Vec<CalendarEvent>,
    on_event_select: Callback<CalendarEvent>,
) -> impl IntoView {
    let items = all_day_events
        .into_iter()
        .map(|event| {
            let is_first_day = is_same_day(current_date, event.start);
            let is_last_day = is_same_day(current_date, event.end);
            let on_click = event_click(on_event_select, event.clone());
            view! {
                <EventItem
                    on_click=on_click
                    event=event
                    view=CalendarView::Month
                    is_first_day=is_first_day
                    is_last_day=is_last_day
                    content=MonthContent::Title
                />
            }
        })
        .collect_view();
    view! {
        <div class=ALL_DAY_ROW>
            <div class=ALL_DAY_LABEL>"All day"</div>
            <div class="relative p-1">{items}</div>
        </div>
    }
}

/// The current time line, drawn once the page knows the time and only on the day it falls on.
fn day_time_line(minute: Option<Moment>, current_date: Moment) -> Option<impl IntoView> {
    let now = minute?;
    if !is_now_in_view(now, current_date, CalendarView::Day) {
        return None;
    }
    Some(current_time_line(current_time_position_of(now)))
}

/// One day on an hour grid: its spans in a band on top, its timed events
/// placed at their time, and a click on a free quarter hour plans one there.
#[component]
pub fn DayView(
    #[prop(into)] current_date: Signal<Moment>,
    #[prop(into)] events: Signal<Vec<CalendarEvent>>,
    #[prop(into)] on_event_select: Callback<CalendarEvent>,
    #[prop(into)] on_event_create: Callback<Moment>,
) -> impl IntoView {
    let minute = use_current_minute();
    let label = Signal::derive(move || weekday_month_day(current_date.get()));
    let grid = move || {
        let current_date = current_date.get();
        let hours = hours_of_day(current_date);
        let day_events = events.with(|events| {
            events
                .iter()
                .filter(|event| occurs_on_day(event, current_date))
                .cloned()
                .collect::<Vec<CalendarEvent>>()
        });
        let (all_day_events, timed_events): (Vec<CalendarEvent>, Vec<CalendarEvent>) =
            day_events.into_iter().partition(is_multi_day_event);
        let placed = position_timed_events(&timed_events, current_date);
        let show_all_day_section = !all_day_events.is_empty();
        let band = show_all_day_section
            .then(|| all_day_band(current_date, all_day_events, on_event_select));
        view! {
            {band}
            <div class=DAY_COLUMNS>
                <div class="hairline-r border-border">{hour_labels(&hours)}</div>
                <div class="relative">
                    {positioned_events(placed, CalendarView::Day, on_event_select)}
                    {move || day_time_line(minute.get(), current_date)}
                    {quarter_slots(current_date, &hours, on_event_create)}
                </div>
            </div>
        }
    };
    view! {
        <div data-slot="day-view" class="hairline-t border-border flex min-h-0 flex-1 flex-col">
            <TimeGridScroller label=label>{grid}</TimeGridScroller>
        </div>
    }
    .into_any()
}
