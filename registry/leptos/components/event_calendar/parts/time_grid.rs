//! The pieces the week and day views share: the scrolling area, the hour
//! labels, the current time line, the placed events and the quarter-hour slots.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;

use super::calendar_time::{HOUR_MS, Moment, at_time, day_of, hour_label, hours_of, start_of_day};
use super::constants::{END_HOUR, SCROLL_TO_HOUR, START_HOUR, WEEK_CELLS_HEIGHT};
use super::draggable_event::DraggableEvent;
use super::droppable_cell::DroppableCell;
use super::event_item::event_click;
use super::types::{CalendarEvent, CalendarView};
use super::utils::PositionedEvent;

const SCROLLER: &str = "max-h-(--calendar-scroll-height) min-h-0 flex-1 overflow-auto outline-none focus-visible:ring-ring/25 rounded-b-xl focus-visible:ring-[3px] focus-visible:ring-inset";

const HOUR_ROW: &str = "hairline-b border-border relative h-(--week-cells-height) last:border-b-0";

const QUARTER_SLOT: &str = "not-data-dragging:hover:bg-foreground/[0.03] absolute h-[calc(var(--week-cells-height)/4)] w-full cursor-pointer";

/// The hour labels sit half a line above their row, so the first one stays readable.
const HOUR_LABEL_ROOM_PX: f64 = 16.0;

const QUARTERS: [i64; 4] = [0, 1, 2, 3];

const MINUTES_PER_QUARTER: i64 = 15;

/// Where the area opens: the morning, with room for its hour label.
fn scroll_start_px() -> i32 {
    let hour_top = (SCROLL_TO_HOUR - START_HOUR) as f64 * WEEK_CELLS_HEIGHT;
    let scroll_top = hour_top - HOUR_LABEL_ROOM_PX;
    scroll_top as i32
}

/// The hours of a day, from the first hour of the grid to the last.
pub fn hours_of_day(day: Moment) -> Vec<Moment> {
    let day_start = start_of_day(day);
    (START_HOUR..END_HOUR)
        .map(|hour| day_start + hour * HOUR_MS)
        .collect()
}

/// The scrolling area of the week and day views. It opens on the morning,
/// keeps the day headers on top and the hours on the left, and can be
/// scrolled from the keyboard.
#[component]
pub fn TimeGridScroller(#[prop(into)] label: Signal<String>, children: Children) -> impl IntoView {
    let scroller = NodeRef::<html::Div>::new();
    // Effects run once the area is in the page.
    Effect::new(move |_| {
        let Some(scroller) = scroller.get() else {
            return;
        };
        scroller.set_scroll_top(scroll_start_px());
    });
    view! {
        <div node_ref=scroller role="region" aria-label=label tabindex="0" class=SCROLLER>
            {children()}
        </div>
    }
}

/// One row per hour, labelled from the second hour on.
pub fn hour_labels(hours: &[Moment]) -> impl IntoView + use<> {
    hours
        .iter()
        .enumerate()
        .map(|(index, hour)| {
            let has_label = index > 0;
            let label = has_label.then(|| {
                view! {
                    <span class="bg-card text-muted-foreground absolute -top-3 left-0 flex h-6 w-full items-center justify-end pe-2 text-[10px] tabular-nums @3xl:text-xs">
                        {hour_label(*hour)}
                    </span>
                }
            });
            view! { <div class=HOUR_ROW>{label}</div> }
        })
        .collect_view()
}

/// A line across the grid at the current time.
pub fn current_time_line(position: f64) -> impl IntoView {
    let style = format!("top:{position}%");
    view! {
        <div aria-hidden="true" class="pointer-events-none absolute inset-x-0 z-20" style=style>
            <div class="relative flex items-center">
                <div class="bg-primary absolute -left-1 size-2 rounded-full"></div>
                <div class="bg-primary h-0.5 w-full"></div>
            </div>
        </div>
    }
}

fn positioned_style_of(positioned: &PositionedEvent) -> String {
    let left = positioned.left * 100.0;
    let width = positioned.width * 100.0;
    format!(
        "top:{}px;height:{}px;left:{left}%;width:{width}%;z-index:{}",
        positioned.top, positioned.height, positioned.z_index
    )
}

/// The timed events of a day, each placed at its time.
pub fn positioned_events(
    positioned_events: Vec<PositionedEvent>,
    view: CalendarView,
    on_event_select: Callback<CalendarEvent>,
) -> impl IntoView {
    positioned_events
        .into_iter()
        .map(|positioned| {
            let style = positioned_style_of(&positioned);
            let on_click = event_click(on_event_select, positioned.event.clone());
            view! {
                <div
                    class="absolute z-10 px-0.5"
                    style=style
                    on:click=|click: ev::MouseEvent| click.stop_propagation()
                >
                    <div class="size-full">
                        <DraggableEvent
                            event=positioned.event
                            view=view
                            on_click=on_click
                            show_time=true
                            height=positioned.height
                        />
                    </div>
                </div>
            }
        })
        .collect_view()
}

fn quarter_style_of(quarter: i64) -> String {
    format!("top:calc(var(--week-cells-height) / 4 * {quarter})")
}

/// Four click targets per hour, one for each quarter.
pub fn quarter_slots(
    day: Moment,
    hours: &[Moment],
    on_event_create: Callback<Moment>,
) -> impl IntoView + use<> {
    hours
        .iter()
        .map(|hour| {
            let hour_value = hours_of(*hour);
            let slots = QUARTERS
                .iter()
                .map(|quarter| {
                    let minute = quarter * MINUTES_PER_QUARTER;
                    let create_event_at = move |()| {
                        let start_time = at_time(day_of(day), hour_value, minute);
                        on_event_create.run(start_time);
                    };
                    view! {
                        <DroppableCell class=QUARTER_SLOT style=quarter_style_of(*quarter) on_click=create_event_at />
                    }
                })
                .collect_view();
            view! { <div class=HOUR_ROW>{slots}</div> }
        })
        .collect_view()
}
