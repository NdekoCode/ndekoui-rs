//! Seven days on an hour grid, with the spans of the week in a band on top.

use leptos::prelude::*;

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

fn day_heading_content(day: Moment) -> impl IntoView {
    view! {
        <span class="text-muted-foreground text-xs">{short_weekday_name(day)}</span>
        <span class=DAY_NUMBER>{day_number(day)}</span>
    }
}

fn day_heading(day: Moment, on_day_select: Option<Callback<Moment>>) -> AnyView {
    let is_today_column = is_today(day);
    let today = flag_of(is_today_column);
    let Some(on_day_select) = on_day_select else {
        return view! {
            <div class="group/day flex items-center justify-center gap-1.5 py-2" data-today=today>
                {day_heading_content(day)}
            </div>
        }
        .into_any();
    };
    view! {
        <div class="flex justify-center py-1.5">
            <button
                type="button"
                class="group/day hover:bg-foreground/5 focus-visible:ring-ring/25 flex cursor-pointer items-center gap-1.5 rounded-md px-1.5 py-0.5 transition-colors duration-150 outline-none focus-visible:ring-[3px]"
                data-today=today
                aria-label=weekday_month_day(day)
                aria-current=aria_current_date_of(is_today_column)
                on:click=move |_| on_day_select.run(day)
            >
                {day_heading_content(day)}
            </button>
        </div>
    }
    .into_any()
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
    on_event_select: Callback<CalendarEvent>,
) -> AnyView {
    let is_first_day = is_same_day(day, event.start);
    let is_last_day = is_same_day(day, event.end);
    let on_click = event_click(on_event_select, event.clone());
    if shows_title {
        return view! {
            <EventItem
                on_click=on_click
                event=event
                view=CalendarView::Month
                is_first_day=is_first_day
                is_last_day=is_last_day
                content=MonthContent::Title
            />
        }
        .into_any();
    }
    view! {
        <EventItem
            on_click=on_click
            event=event
            view=CalendarView::Month
            tab_index=-1
            is_first_day=is_first_day
            is_last_day=is_last_day
            content=MonthContent::HiddenTitle
        />
    }
    .into_any()
}

fn all_day_cell(
    day: Moment,
    is_first_column: bool,
    week_start: Moment,
    events: &[CalendarEvent],
    on_event_select: Callback<CalendarEvent>,
) -> impl IntoView + use<> {
    let items = events
        .iter()
        .filter(|event| occurs_on_day(event, day))
        .map(|event| {
            let shows_title = shows_title_on(event, day, is_first_column, week_start);
            all_day_item(event.clone(), day, shows_title, on_event_select)
        })
        .collect_view();
    view! { <div class="hairline-r border-border relative p-1 last:border-r-0">{items}</div> }
}

/// The current time line of a day column, drawn once the page knows the
/// time and only in today's column of the week on screen.
fn week_time_line(
    minute: Option<Moment>,
    current_date: Moment,
    day: Moment,
) -> Option<impl IntoView> {
    let now = minute?;
    if !is_today(day) {
        return None;
    }
    if !is_now_in_view(now, current_date, CalendarView::Week) {
        return None;
    }
    Some(current_time_line(current_time_position_of(now)))
}

/// What the columns of the week need to draw themselves.
#[derive(Clone, Copy)]
struct WeekContext {
    current_date: Moment,
    minute: ReadSignal<Option<Moment>>,
    on_event_select: Callback<CalendarEvent>,
    on_event_create: Callback<Moment>,
}

fn day_column(
    day: Moment,
    hours: &[Moment],
    events: &[CalendarEvent],
    context: WeekContext,
) -> impl IntoView + use<> {
    let is_today_column = is_today(day);
    let timed_events = events
        .iter()
        .filter(|event| !is_multi_day_event(event))
        .filter(|event| occurs_on_day(event, day))
        .cloned()
        .collect::<Vec<CalendarEvent>>();
    let placed = position_timed_events(&timed_events, day);
    let WeekContext {
        current_date,
        minute,
        on_event_select,
        on_event_create,
    } = context;
    view! {
        <div
            class="hairline-r border-border data-today:bg-primary/[0.025] relative last:border-r-0"
            data-today=flag_of(is_today_column)
        >
            {positioned_events(placed, CalendarView::Week, on_event_select)}
            {move || week_time_line(minute.get(), current_date, day)}
            {quarter_slots(day, hours, on_event_create)}
        </div>
    }
}

/// Seven days on an hour grid: the spans of the week in a band on top, the
/// timed events placed at their time, and a click on a free quarter hour
/// plans one there.
#[component]
pub fn WeekView(
    #[prop(into)] current_date: Signal<Moment>,
    #[prop(into)] events: Signal<Vec<CalendarEvent>>,
    #[prop(into)] on_event_select: Callback<CalendarEvent>,
    #[prop(into)] on_event_create: Callback<Moment>,
    /// Opens a day from its heading. Without it the headings are plain text.
    #[prop(default = None)]
    on_day_select: Option<Callback<Moment>>,
) -> impl IntoView {
    let minute = use_current_minute();
    let label = Signal::derive(move || {
        let week_start = week_days_of(current_date.get())[0];
        format!("Week of {}", long_month_day(week_start))
    });
    let grid = move || {
        let current_date = current_date.get();
        let days = week_days_of(current_date);
        let week_start = days[0];
        let hours = hours_of_day(current_date);
        let context = WeekContext {
            current_date,
            minute,
            on_event_select,
            on_event_create,
        };
        events.with(|events| {
            let all_day_events = events
                .iter()
                .filter(|event| is_multi_day_event(event))
                .filter(|event| days.iter().any(|day| occurs_on_day(event, *day)))
                .cloned()
                .collect::<Vec<CalendarEvent>>();
            let show_all_day_section = !all_day_events.is_empty();
            let headings = days
                .iter()
                .map(|day| day_heading(*day, on_day_select))
                .collect_view();
            let band = show_all_day_section.then(|| {
                let cells = days
                    .iter()
                    .enumerate()
                    .map(|(day_index, day)| {
                        all_day_cell(
                            *day,
                            day_index == 0,
                            week_start,
                            &all_day_events,
                            on_event_select,
                        )
                    })
                    .collect_view();
                view! {
                    <div class=ALL_DAY_ROW>
                        <div class=ALL_DAY_LABEL>"All day"</div>
                        {cells}
                    </div>
                }
            });
            let columns = days
                .iter()
                .map(|day| day_column(*day, &hours, events, context))
                .collect_view();
            view! {
                <div class="min-w-[42rem] @3xl:min-w-0">
                    <div class="bg-card hairline-b border-border sticky top-0 z-30">
                        <div class=WEEK_COLUMNS>
                            <div class=STICKY_GUTTER></div>
                            {headings}
                        </div>
                        {band}
                    </div>
                    <div class=WEEK_COLUMNS>
                        <div class=HOUR_GUTTER>{hour_labels(&hours)}</div>
                        {columns}
                    </div>
                </div>
            }
        })
    };
    view! {
        <div data-slot="week-view" class="flex min-h-0 flex-1 flex-col">
            <TimeGridScroller label=label>{grid}</TimeGridScroller>
        </div>
    }
    .into_any()
}
