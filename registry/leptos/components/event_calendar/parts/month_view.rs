//! A month of events where spans read as bars and timed events as a dot
//! with their time, and busy days fold into a list.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::motion::{MeasuredElement, use_measured_size};

use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};

use super::calendar_time::{
    Moment, add_days, at_time, day_number, day_of, is_same_day, is_today, now, short_weekday_name,
    start_of, weekday_month_day,
};
use super::constants::{DEFAULT_START_HOUR, EVENT_GAP, EVENT_HEIGHT, WEEK_STARTS_ON};
use super::draggable_event::DraggableEvent;
use super::droppable_cell::DroppableCell;
use super::event_item::{EventItem, MonthContent, event_click};
use super::navigation::{day_key_of, week_days_of};
use super::types::{CalendarEvent, CalendarView};
use super::use_event_visibility::visible_count_of;
use super::use_roving_day::{RovingDay, use_roving_day};
use super::utils::{
    all_events_for_day, aria_current_date_of, event_count_label_of, events_for_day, flag_of,
    sort_events, spanning_events_for_day,
};

const DAY_NUMBER: &str = "mt-1 inline-flex size-6 shrink-0 items-center justify-center self-start rounded-full text-[13px] tabular-nums data-today:bg-primary data-today:font-medium data-today:text-primary-foreground";

const DAY_NUMBER_BUTTON: &str = concat!(
    "mt-1 inline-flex size-6 shrink-0 items-center justify-center self-start rounded-full text-[13px] tabular-nums data-today:bg-primary data-today:font-medium data-today:text-primary-foreground ",
    "cursor-pointer outline-none transition-[background-color,scale] duration-150 ease-(--ease-out-strong) active:scale-90 ",
    "not-data-today:hover:bg-foreground/[0.07] focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

/// Room for two events on a narrow calendar, up to four on a wide one.
const CELL_CONTENT: &str = "flex-1 min-h-[calc((var(--event-height)+var(--event-gap))*2)] @2xl:min-h-[calc((var(--event-height)+var(--event-gap))*3)] @4xl:min-h-[calc((var(--event-height)+var(--event-gap))*4)]";

/// Room for one event when the rows share the height of the calendar.
const CELL_CONTENT_FILL: &str = "flex-1 min-h-[calc(var(--event-height)+var(--event-gap))]";

const GRID: &str = "grid min-h-0 flex-1 auto-rows-fr";

const GRID_FILL: &str = "grid min-h-0 flex-1 auto-rows-fr overflow-y-auto";

const MORE_TRIGGER: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 hover:bg-foreground/5 mt-(--event-gap) flex h-(--event-height) w-full cursor-pointer items-center overflow-hidden rounded-sm px-1 text-left text-[11px] font-medium tabular-nums outline-none select-none focus-visible:ring-[3px] @3xl:px-1.5 @3xl:text-xs";

const DAYS_PER_WEEK: usize = 7;

fn day_label_of(day: Moment, event_count: usize) -> String {
    let date = weekday_month_day(day);
    if event_count == 0 {
        return date;
    }
    let count_label = event_count_label_of(event_count);
    format!("{date}, {count_label}")
}

/// The days of the weeks that hold the month of `current_date`, from Sunday.
fn month_days_of(current_date: Moment) -> Vec<Moment> {
    let first_day = day_of(current_date).start_of_month();
    let last_day = first_day.end_of_month();
    let calendar_start = first_day.start_of_week(WEEK_STARTS_ON);
    let calendar_end = last_day.end_of_week(WEEK_STARTS_ON);
    let day_total = calendar_end.days_since(calendar_start) + 1;
    let start = start_of(calendar_start);
    (0..day_total).map(|index| add_days(start, index)).collect()
}

/// The events of a busy day that do not fit its cell, in a popover.
#[component]
fn MoreEvents(
    day: Moment,
    events: Vec<CalendarEvent>,
    remaining_count: usize,
    on_event_select: Callback<CalendarEvent>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let day_label = weekday_month_day(day);
    let trigger_label = format!("{remaining_count} more on {day_label}");
    let events = StoredValue::new(sort_events(&events));
    let select_event = Callback::new(move |event: CalendarEvent| {
        is_open.set(false);
        on_event_select.run(event);
    });
    let items = move || {
        events
            .get_value()
            .into_iter()
            .map(|event| {
                let is_first_day = is_same_day(day, event.start);
                let is_last_day = is_same_day(day, event.end);
                let on_click = event_click(select_event, event.clone());
                view! {
                    <EventItem
                        on_click=on_click
                        event=event
                        view=CalendarView::Month
                        show_time=true
                        is_first_day=is_first_day
                        is_last_day=is_last_day
                    />
                }
            })
            .collect_view()
    };
    let content_style = format!("--event-height:{EVENT_HEIGHT}px;--event-gap:{EVENT_GAP}px");
    let heading = StoredValue::new(day_label);
    view! {
        <div class="contents" on:click=|click: ev::MouseEvent| click.stop_propagation()>
            <Popover
                open=is_open
                on_open_change=move |(open, _reason): (bool, OpenChangeReason)| is_open.set(open)
            >
                <PopoverTrigger class=MORE_TRIGGER attr:aria-label=trigger_label>
                    {format!("+{remaining_count} more")}
                </PopoverTrigger>
                <PopoverContent class="w-60 p-2">
                    // The layer leaves the calendar, so it carries the event sizes itself.
                    <div class="contents" style=content_style.clone()>
                        <p class="px-1.5 pt-1 pb-0.5 text-[13px] font-medium">{heading.get_value()}</p>
                        <div class="flex flex-col">{items}</div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
    .into_any()
}

fn day_event(
    event: CalendarEvent,
    day: Moment,
    is_hidden: bool,
    on_event_select: Callback<CalendarEvent>,
) -> impl IntoView {
    let is_first_day = is_same_day(day, event.start);
    let is_last_day = is_same_day(day, event.end);
    let on_click = event_click(on_event_select, event.clone());
    let hidden = flag_of(is_hidden);
    if !is_first_day {
        return view! {
            <div class="aria-hidden:hidden" aria-hidden=hidden>
                <EventItem
                    on_click=on_click
                    event=event
                    view=CalendarView::Month
                    tab_index=-1
                    is_first_day=is_first_day
                    is_last_day=is_last_day
                    content=MonthContent::Blank
                />
            </div>
        }
        .into_any();
    }
    view! {
        <div class="aria-hidden:hidden" aria-hidden=hidden>
            <DraggableEvent
                event=event
                view=CalendarView::Month
                on_click=on_click
                is_first_day=is_first_day
                is_last_day=is_last_day
            />
        </div>
    }
    .into_any()
}

fn day_number_of(
    day: Moment,
    event_count: usize,
    roving: RovingDay,
    on_day_select: Option<Callback<Moment>>,
) -> AnyView {
    let is_today_cell = is_today(day);
    let today = flag_of(is_today_cell);
    let number = day_number(day);
    let Some(on_day_select) = on_day_select else {
        return view! { <span class=DAY_NUMBER data-today=today>{number}</span> }.into_any();
    };
    let open_day = move |click: ev::MouseEvent| {
        click.stop_propagation();
        on_day_select.run(day);
    };
    view! {
        <button
            type="button"
            class=DAY_NUMBER_BUTTON
            data-today=today
            data-day=day_key_of(day)
            tabindex=move || roving.tab_index_of(day)
            aria-label=day_label_of(day, event_count)
            aria-current=aria_current_date_of(is_today_cell)
            on:click=open_day
            on:focus=move |_| roving.remember_day(day)
            on:keydown=move |key_event| roving.handle_key_down(key_event)
        >
            {number}
        </button>
    }
    .into_any()
}

fn cell_content_class_of(fill_height: bool) -> &'static str {
    if fill_height {
        return CELL_CONTENT_FILL;
    }
    CELL_CONTENT
}

fn grid_class_of(fill_height: bool) -> &'static str {
    if fill_height {
        return GRID_FILL;
    }
    GRID
}

/// The events of a cell. The first cell is measured: its height sets how many events fit.
fn cell_content(
    is_reference_cell: bool,
    measured: MeasuredElement,
    class: &'static str,
    children: impl IntoView + 'static,
) -> AnyView {
    if is_reference_cell {
        return view! { <div node_ref=measured.node() class=class>{children}</div> }.into_any();
    }
    view! { <div class=class>{children}</div> }.into_any()
}

/// What every cell of the month needs to draw itself.
#[derive(Clone, Copy)]
struct CellContext {
    current_date: Moment,
    roving: RovingDay,
    measured: MeasuredElement,
    content_height: Option<f64>,
    cell_content_class: &'static str,
    on_event_select: Callback<CalendarEvent>,
    on_event_create: Callback<Moment>,
    on_day_select: Option<Callback<Moment>>,
}

fn month_cell(
    day: Moment,
    is_reference_cell: bool,
    events: &[CalendarEvent],
    context: CellContext,
) -> impl IntoView + use<> {
    let day_events = events_for_day(events, day);
    let spanning_events = spanning_events_for_day(events, day);
    let cell_events = sort_events(&[spanning_events, day_events].concat());
    let is_current_month = day_of(day).is_same_month(day_of(context.current_date));
    let visible_count = visible_count_of(context.content_height, cell_events.len());
    let remaining_count = cell_events.len() - visible_count;
    let is_measured = context.content_height.is_some();
    let has_more = is_measured && remaining_count > 0;
    let more_events = all_events_for_day(events, day);
    let on_event_create = context.on_event_create;
    let create_event_on = move |()| {
        let start_time = at_time(day_of(day), DEFAULT_START_HOUR, 0);
        on_event_create.run(start_time);
    };
    let event_count = cell_events.len();
    let shown_events = (visible_count > 0).then(|| {
        cell_events
            .into_iter()
            .enumerate()
            .map(|(index, event)| {
                day_event(event, day, index >= visible_count, context.on_event_select)
            })
            .collect_view()
    });
    let more = has_more.then(|| {
        view! {
            <MoreEvents
                day=day
                events=more_events
                remaining_count=remaining_count
                on_event_select=context.on_event_select
            />
        }
    });
    let number = day_number_of(day, event_count, context.roving, context.on_day_select);
    let content = cell_content(
        is_reference_cell,
        context.measured,
        context.cell_content_class,
        view! { {shown_events}{more} },
    );
    view! {
        <div
            class="hairline-b hairline-r border-border data-outside-cell:bg-foreground/[0.025] data-outside-cell:text-muted-foreground last:border-r-0"
            data-outside-cell=flag_of(!is_current_month)
        >
            <DroppableCell
                class="not-data-dragging:hover:bg-foreground/[0.02] cursor-pointer"
                on_click=create_event_on
            >
                {number}
                {content}
            </DroppableCell>
        </div>
    }
}

/// A month of weeks, each day listing the events that fit and a "more" button for the rest.
#[component]
pub fn MonthView(
    #[prop(into)] current_date: Signal<Moment>,
    #[prop(into)] events: Signal<Vec<CalendarEvent>>,
    #[prop(into)] on_event_select: Callback<CalendarEvent>,
    #[prop(into)] on_event_create: Callback<Moment>,
    /// Opens a day, for example in the day view. Without it the day numbers are plain text.
    #[prop(default = None)]
    on_day_select: Option<Callback<Moment>>,
    /// The rows share the height of the calendar instead of growing to their events.
    #[prop(optional)]
    fill_height: bool,
) -> impl IntoView {
    let month_start = Memo::new(move |_| {
        let first_day = day_of(current_date.get()).start_of_month();
        start_of(first_day)
    });
    let month_end = Memo::new(move |_| {
        let last_day = day_of(current_date.get()).end_of_month();
        start_of(last_day)
    });
    let measured = use_measured_size();
    // Only a new height draws the cells again, not each new measure.
    let content_height = Memo::new(move |_| measured.size().map(|size| size.height));
    let roving = use_roving_day(current_date, month_start.into(), month_end.into());
    let weekdays = week_days_of(now())
        .into_iter()
        .map(|weekday| {
            view! {
                <div class="text-muted-foreground py-2 text-center text-xs @3xl:text-[13px]">
                    {short_weekday_name(weekday)}
                </div>
            }
        })
        .collect_view();
    let weeks = move || {
        let current_date = current_date.get();
        let content_height = content_height.get();
        let context = CellContext {
            current_date,
            roving,
            measured,
            content_height,
            cell_content_class: cell_content_class_of(fill_height),
            on_event_select,
            on_event_create,
            on_day_select,
        };
        let days = month_days_of(current_date);
        events.with(|events| {
            days.chunks(DAYS_PER_WEEK)
                .enumerate()
                .map(|(week_index, week)| {
                    let cells = week
                        .iter()
                        .enumerate()
                        .map(|(day_index, day)| {
                            let is_reference_cell = week_index == 0 && day_index == 0;
                            month_cell(*day, is_reference_cell, events, context)
                        })
                        .collect_view();
                    view! { <div class="grid grid-cols-7 [&:last-child>*]:border-b-0">{cells}</div> }
                })
                .collect_view()
        })
    };
    view! {
        <div data-slot="month-view" class="flex min-h-0 flex-1 flex-col">
            <div class="hairline-b border-border grid grid-cols-7">{weekdays}</div>
            <div class=grid_class_of(fill_height)>{weeks}</div>
        </div>
    }
    .into_any()
}
