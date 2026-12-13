//! One event on the calendar: a block on the hour grid, or a bar or a dot row in a month.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::calendar_time::{MINUTE_MS, compact_clock_label, is_past};
use super::types::{CalendarEvent, CalendarView};
use super::utils::{
    border_radius_classes, event_chip_style, flag_of, is_multi_day_event, time_range_label_of,
};

const SHORT_EVENT_MINUTES: i64 = 45;

const EVENT_SHARED: &str = concat!(
    "flex size-full min-w-0 cursor-pointer select-none overflow-hidden text-left outline-none ",
    "transition-[opacity,background-color] duration-150 ease-(--ease-out-strong) ",
    "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-solid focus-visible:outline-ring ",
    "data-dragging:cursor-grabbing data-past-event:opacity-60",
);

/// A filled block: timed events on the hour grid and anything that spans whole days.
const EVENT_BLOCK: &str = "chip-3d px-1.5 font-medium data-dragging:drop-shadow-lg @3xl:px-2";

/// A dot and a line of text: a timed event inside a month cell, lighter than a span.
const EVENT_DOT_ROW: &str = "items-center gap-1.5 rounded-sm px-1 text-foreground hover:bg-foreground/5 data-dragging:surface-raised @3xl:px-1.5";

const MONTH_EVENT: &str =
    "mt-(--event-gap) h-(--event-height) items-center text-[11px] @3xl:text-xs";

/// What a month bar or dot shows: its own label, nothing (a copy of a
/// multi-day event), or its title alone, seen or kept for its width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MonthContent {
    #[default]
    Label,
    Blank,
    Title,
    HiddenTitle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EventShape {
    Block,
    Dot,
}

fn shape_class_of(shape: EventShape, is_first_day: bool, is_last_day: bool) -> String {
    if shape == EventShape::Dot {
        return EVENT_DOT_ROW.to_string();
    }
    let radius = border_radius_classes(is_first_day, is_last_day);
    cn(&[EVENT_BLOCK, radius])
}

fn accessible_label_of(event: &CalendarEvent) -> String {
    if event.all_day {
        return format!("{}, all day", event.title);
    }
    let range = time_range_label_of(event.start, event.end);
    format!("{}, {range}", event.title)
}

/// Times stay visible in a popover or a drag preview, and follow the cell width elsewhere.
fn month_time_class_of(show_time: bool) -> &'static str {
    if show_time {
        return "";
    }
    "hidden @3xl:inline"
}

fn event_time_label_of(event: &CalendarEvent) -> String {
    if event.all_day {
        return "All day".to_string();
    }
    time_range_label_of(event.start, event.end)
}

fn shape_of(event: &CalendarEvent) -> EventShape {
    if is_multi_day_event(event) {
        return EventShape::Block;
    }
    EventShape::Dot
}

fn is_short(event: &CalendarEvent) -> bool {
    let minutes = (event.end - event.start) / MINUTE_MS;
    minutes < SHORT_EVENT_MINUTES
}

fn layout_class_of(is_short_event: bool) -> &'static str {
    if is_short_event {
        return "items-center";
    }
    "flex-col"
}

/// The button every event shape is drawn in.
#[allow(clippy::too_many_arguments)]
fn event_button(
    event: &CalendarEvent,
    shape: EventShape,
    is_first_day: bool,
    is_last_day: bool,
    tab_index: Option<i32>,
    on_click: Callback<ev::MouseEvent>,
    class: &str,
    content: AnyView,
) -> impl IntoView + use<> {
    let shape_class = shape_class_of(shape, is_first_day, is_last_day);
    let classes = cn(&[EVENT_SHARED, &shape_class, class]);
    let style = event_chip_style(event.color);
    let past = flag_of(is_past(event.end));
    let label = accessible_label_of(event);
    view! {
        <button
            type="button"
            class=classes
            style=style
            data-past-event=past
            on:click=move |click| on_click.run(click)
            aria-label=label
            tabindex=tab_index
        >
            {content}
        </button>
    }
}

fn month_dot_label(event: &CalendarEvent, show_time: bool) -> AnyView {
    let time_class = cn(&[
        "text-muted-foreground shrink-0 tabular-nums",
        month_time_class_of(show_time),
    ]);
    let clock = compact_clock_label(event.start);
    let title = event.title.clone();
    view! {
        <span aria-hidden="true" class="size-1.5 shrink-0 rounded-full bg-(--chip)"></span>
        <span class=time_class>{clock}</span>
        <span class="truncate font-medium">{title}</span>
    }
    .into_any()
}

fn month_bar_label(event: &CalendarEvent, show_time: bool) -> AnyView {
    let is_timed = !event.all_day;
    let time_class = cn(&[
        "font-normal tabular-nums opacity-75",
        month_time_class_of(show_time),
    ]);
    let clock = compact_clock_label(event.start);
    let title = event.title.clone();
    view! {
        <span class="truncate">
            <Show when=move || is_timed>
                <span class=time_class.clone()>{clock.clone()}" "</span>
            </Show>
            {title}
        </span>
    }
    .into_any()
}

fn title_class_of(content: MonthContent) -> &'static str {
    if content == MonthContent::HiddenTitle {
        return "truncate invisible";
    }
    "truncate"
}

fn month_content_of(event: &CalendarEvent, content: MonthContent, show_time: bool) -> AnyView {
    if content == MonthContent::Blank {
        return view! { <span aria-hidden="true"></span> }.into_any();
    }
    if content == MonthContent::Label {
        return match shape_of(event) {
            EventShape::Block => month_bar_label(event, show_time),
            EventShape::Dot => month_dot_label(event, show_time),
        };
    }
    let title_class = title_class_of(content);
    let title = event.title.clone();
    view! {
        <span class=title_class aria-hidden="true">
            {title}
        </span>
    }
    .into_any()
}

fn grid_block_content(event: &CalendarEvent, show_time: bool) -> AnyView {
    let title = event.title.clone();
    let clock = compact_clock_label(event.start);
    if is_short(event) {
        return view! {
            <span class="truncate">
                {title}
                " "
                <Show when=move || show_time>
                    <span class="font-normal tabular-nums opacity-75">{clock.clone()}</span>
                </Show>
            </span>
        }
        .into_any();
    }
    let time_label = event_time_label_of(event);
    view! {
        <span class="truncate">{title}</span>
        <Show when=move || show_time>
            <span class="truncate font-normal tabular-nums opacity-75">{time_label.clone()}</span>
        </Show>
    }
    .into_any()
}

/// An event as a block on the hour grid, or a bar or a dot row in a month.
#[component]
pub fn EventItem(
    event: CalendarEvent,
    view: CalendarView,
    #[prop(into)] on_click: Callback<ev::MouseEvent>,
    #[prop(optional)] show_time: bool,
    #[prop(default = true)] is_first_day: bool,
    #[prop(default = true)] is_last_day: bool,
    /// `-1` for the copies of a multi-day event, so it takes one tab stop.
    #[prop(optional)]
    tab_index: Option<i32>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] content: MonthContent,
) -> impl IntoView {
    if view == CalendarView::Month {
        let shape = shape_of(&event);
        let month_class = cn(&[MONTH_EVENT, &class]);
        let content = month_content_of(&event, content, show_time);
        return event_button(
            &event,
            shape,
            is_first_day,
            is_last_day,
            tab_index,
            on_click,
            &month_class,
            content,
        )
        .into_any();
    }
    let layout_class = layout_class_of(is_short(&event));
    let grid_class = cn(&["py-1 text-[11px] @3xl:text-xs", layout_class, &class]);
    let content = grid_block_content(&event, show_time);
    event_button(
        &event,
        EventShape::Block,
        is_first_day,
        is_last_day,
        tab_index,
        on_click,
        &grid_class,
        content,
    )
    .into_any()
}

/// Opens the clicked event, without letting the click plan a new event in the cell behind it.
pub fn event_click(
    on_event_select: Callback<CalendarEvent>,
    event: CalendarEvent,
) -> Callback<ev::MouseEvent> {
    Callback::new(move |click: ev::MouseEvent| {
        click.stop_propagation();
        on_event_select.run(event.clone());
    })
}
