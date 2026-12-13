//! The full calendar: a header with the period, the way to move through it
//! and the view switcher, then the chosen view, and the dialog that edits events.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::time::Frames;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::Button;

use super::agenda_view::AgendaView;
use super::calendar_dnd_context::CalendarDndProvider;
use super::calendar_header::CalendarHeader;
use super::calendar_time::{Moment, now};
use super::constants::{
    EVENT_COLORS, EVENT_GAP, EVENT_HEIGHT, SCROLL_AREA_HEIGHT, WEEK_CELLS_HEIGHT, all_views,
};
use super::day_events_panel::DayEventsPanel;
use super::day_view::DayView;
use super::event_dialog::EventDialog;
use super::month_view::MonthView;
use super::navigation::{period_key_of, shift_date};
use super::types::{CalendarEvent, CalendarView, EventColorOption};
use super::use_event_editor::{EventEditor, use_event_editor};
use super::use_event_list::EventList;
use super::utils::default_start_of;
use super::view_switcher::ViewSwitcher;
use super::week_view::WeekView;
use super::year_view::YearView;

const ROOT: &str = "@container bg-card hairline-ring ring-border flex w-full min-w-0 flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The calendar takes the height of its parent, as in an app shell.
const FILL_HEIGHT: &str = "h-full min-h-0";

/// A view that fills the calendar scrolls inside it, with no height cap of its own.
const FILL_SCROLL_HEIGHT: &str = "none";

const FILL_FRAME: &str = "flex min-h-0 flex-1 flex-col";

const FADE_FRAME: &str = "flex flex-col";

const NEW_EVENT: &str = "@max-md:w-8 @max-md:px-0";

/// The new period starts slightly faded rather than blank, so quick clicks never flash.
const FADED_STYLE: &str = "opacity:0.35";

const RECOVERING_STYLE: &str = "opacity:1;transition:opacity 0.16s cubic-bezier(0.23, 1, 0.32, 1)";

const TODAY_SHORTCUT: &str = "t";

/// Where the fade of a new period stands.
#[derive(Clone, Copy, PartialEq)]
enum FadeStep {
    Rest,
    Faded,
    Recovering,
}

fn fade_style_of(step: FadeStep) -> Option<&'static str> {
    match step {
        FadeStep::Rest => None,
        FadeStep::Faded => Some(FADED_STYLE),
        FadeStep::Recovering => Some(RECOVERING_STYLE),
    }
}

fn shortcut_view_of(key: &str) -> Option<CalendarView> {
    match key {
        "d" => Some(CalendarView::Day),
        "w" => Some(CalendarView::Week),
        "m" => Some(CalendarView::Month),
        "y" => Some(CalendarView::Year),
        "a" => Some(CalendarView::Agenda),
        _ => None,
    }
}

fn has_modifier_key(key_event: &KeyboardEvent) -> bool {
    let pressed = key_event.modifiers();
    let modifiers = [pressed.meta(), pressed.ctrl(), pressed.alt()];
    modifiers.contains(&true)
}

fn first_view_of(initial_view: CalendarView, views: &[CalendarView]) -> CalendarView {
    if views.contains(&initial_view) {
        return initial_view;
    }
    views.first().copied().unwrap_or(initial_view)
}

fn root_class_of(fill_height: bool) -> String {
    if fill_height {
        return cn(&[ROOT, FILL_HEIGHT]);
    }
    ROOT.to_string()
}

fn scroll_height_of(fill_height: bool) -> &'static str {
    if fill_height {
        return FILL_SCROLL_HEIGHT;
    }
    SCROLL_AREA_HEIGHT
}

fn root_style_of(fill_height: bool) -> String {
    let scroll_height = scroll_height_of(fill_height);
    format!(
        "--event-height:{EVENT_HEIGHT}px;--event-gap:{EVENT_GAP}px;--week-cells-height:{WEEK_CELLS_HEIGHT}px;--calendar-scroll-height:{scroll_height}"
    )
}

fn direction_towards(target: Moment, from: Moment) -> i64 {
    let difference = target - from;
    difference.signum()
}

/// The new period or view replaces the old one in place, with a short fade and no sliding.
#[component]
fn ViewFade(change_key: String, class: &'static str, children: Element) -> Element {
    let mut step = use_signal(|| FadeStep::Rest);
    let mut previous_key = use_signal(|| change_key.clone());
    // Effects run after the page shows the new period.
    use_effect(use_reactive((&change_key,), move |(key,)| {
        if *previous_key.peek() == key {
            return;
        }
        previous_key.set(key);
        step.set(FadeStep::Faded);
        // The faded look paints for one frame before it eases back.
        spawn(async move {
            let mut frames = Frames::start();
            frames.next().await;
            frames.next().await;
            step.set(FadeStep::Recovering);
        });
    }));
    rsx! {
        div { class, style: fade_style_of(step()), {children} }
    }
}

/// Fills the calendar, each view scrolling inside, or grows and shrinks to the view.
#[component]
fn ViewFrame(fill_height: bool, change_key: String, children: Element) -> Element {
    if fill_height {
        return rsx! {
            ViewFade { change_key, class: FILL_FRAME, {children} }
        };
    }
    rsx! {
        AnimatedSize { class: "m-0 rounded-b-xl", content_class: "p-0",
            ViewFade { change_key, class: FADE_FRAME, {children} }
        }
    }
}

/// With a day view the year opens the picked day; on its own it lists the picked day beside it.
fn year_pane(
    current_date: Moment,
    events: Vec<CalendarEvent>,
    can_open_day: bool,
    on_day_select: EventHandler<Moment>,
    on_month_select: Option<EventHandler<Moment>>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
) -> Element {
    if can_open_day {
        return rsx! {
            div { class: "hairline-t border-border flex min-h-0 flex-1 flex-col",
                YearView {
                    current_date,
                    events,
                    on_day_select,
                    on_month_select,
                }
            }
        };
    }
    rsx! {
        div { class: "hairline-t border-border flex min-h-0 flex-1 flex-col @4xl:grid @4xl:grid-cols-[minmax(0,1fr)_18rem]",
            YearView {
                current_date,
                events: events.clone(),
                on_day_select,
                on_month_select,
                selected_day: current_date,
            }
            DayEventsPanel {
                day: current_date,
                events,
                on_event_select,
                on_event_create,
                class: "hairline-t border-border @4xl:hairline-l px-2 py-4 @4xl:border-t-0 @4xl:py-5",
            }
        }
    }
}

/// The way the title moves when Today is picked: towards today, or not at
/// all when today is already in the period on screen.
fn today_direction_of(today: Moment, current_date: Moment, is_same_period: bool) -> i64 {
    if is_same_period {
        return 0;
    }
    direction_towards(today, current_date)
}

/// The day a new event from the header starts on: today when the period
/// on screen holds it, the current date otherwise.
fn anchor_day_of(today: Moment, current_date: Moment, is_today_in_view: bool) -> Moment {
    if is_today_in_view {
        return today;
    }
    current_date
}

fn is_same_period_of(first: Moment, second: Moment, view: CalendarView) -> bool {
    let first_key = period_key_of(first, view);
    let second_key = period_key_of(second, view);
    first_key == second_key
}

fn change_key_of(date: Moment, view: CalendarView) -> String {
    let period_key = period_key_of(date, view);
    format!("{}-{period_key}", view.name())
}

/// The plus button of the header. It keeps its label on a wide calendar only.
#[component]
fn NewEventButton(class: &'static str, on_click: EventHandler<MouseEvent>) -> Element {
    let classes = cn(&[NEW_EVENT, class]);
    rsx! {
        Button { class: classes, onclick: on_click,
            PlusIcon {}
            span { class: "sr-only @md:not-sr-only", "New event" }
        }
    }
}

/// What the views need from the calendar.
#[derive(Clone, Copy)]
struct ViewContext {
    current_date: Moment,
    can_open_day: bool,
    fill_height: bool,
    open_day: Option<EventHandler<Moment>>,
    open_month: Option<EventHandler<Moment>>,
    select_day: EventHandler<Moment>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
}

fn view_of(
    calendar_view: CalendarView,
    events: Vec<CalendarEvent>,
    context: ViewContext,
) -> Element {
    let ViewContext {
        current_date,
        can_open_day,
        fill_height,
        open_day,
        open_month,
        select_day,
        on_event_select,
        on_event_create,
    } = context;
    match calendar_view {
        CalendarView::Month => rsx! {
            MonthView {
                current_date,
                events,
                on_event_select,
                on_event_create,
                on_day_select: open_day,
                fill_height,
            }
        },
        CalendarView::Week => rsx! {
            WeekView {
                current_date,
                events,
                on_event_select,
                on_event_create,
                on_day_select: open_day,
            }
        },
        CalendarView::Day => rsx! {
            DayView {
                current_date,
                events,
                on_event_select,
                on_event_create,
            }
        },
        CalendarView::Year => year_pane(
            current_date,
            events,
            can_open_day,
            select_day,
            open_month,
            on_event_select,
            on_event_create,
        ),
        CalendarView::Agenda => rsx! {
            AgendaView { current_date, events, on_event_select }
        },
    }
}

/// A calendar of events in the views it is given: day, week, month, year
/// and agenda. Today, previous and next move through the periods, keys
/// switch the views, and a click on an event or a free slot opens the
/// dialog that edits it.
#[component]
pub fn EventCalendar(
    list: EventList,
    /// The views people can switch between, in this order. A single view hides the switcher.
    #[props(default = all_views())]
    views: Vec<CalendarView>,
    /// The day the calendar shows, when the parent drives it, for example from a mini month.
    date: Option<Moment>,
    on_date_change: Option<EventHandler<Moment>>,
    /// Fills the height of its parent, each view scrolling inside, as in an app shell.
    #[props(default)]
    fill_height: bool,
    /// An editor from `use_event_editor`, when something outside the calendar also opens the dialog.
    editor: Option<EventEditor>,
    /// Named colours for the dialog, such as the calendars of an app.
    #[props(default = EVENT_COLORS)]
    color_options: &'static [EventColorOption],
    #[props(default = "Colour")] color_legend: &'static str,
    /// Placed before Today in the header.
    header_start: Option<Element>,
    #[props(default)] new_event_class: &'static str,
) -> Element {
    let own_editor = use_event_editor(list);
    let active_editor = editor.unwrap_or(own_editor);
    let mut own_date = use_signal(now);
    let mut calendar_view = use_signal(|| first_view_of(CalendarView::Month, &views));
    let mut direction = use_signal(|| 0_i64);
    let can_open_day = views.contains(&CalendarView::Day);
    let can_open_month = views.contains(&CalendarView::Month);
    let has_switcher = views.len() > 1;
    let mut change_date = move |next_date: Moment, next_direction: i64| {
        own_date.set(next_date);
        direction.set(next_direction);
        if let Some(on_date_change) = on_date_change {
            on_date_change.call(next_date);
        }
    };
    let change_view = move |next_view: CalendarView| {
        calendar_view.set(next_view);
        direction.set(0);
    };
    let mut navigate = move |step: i64| {
        let own_shown_date = *own_date.peek();
        let shown_date = date.unwrap_or(own_shown_date);
        let shown_view = *calendar_view.peek();
        let next_date = shift_date(shown_date, shown_view, step);
        change_date(next_date, step);
    };
    let mut go_to_today = move || {
        let today = now();
        let own_shown_date = *own_date.peek();
        let shown_date = date.unwrap_or(own_shown_date);
        let shown_view = *calendar_view.peek();
        let is_same_period = is_same_period_of(today, shown_date, shown_view);
        let next_direction = today_direction_of(today, shown_date, is_same_period);
        change_date(today, next_direction);
    };
    let select_day = EventHandler::new(move |day: Moment| {
        if can_open_day {
            calendar_view.set(CalendarView::Day);
        }
        change_date(day, 0);
    });
    let select_month = EventHandler::new(move |month: Moment| {
        calendar_view.set(CalendarView::Month);
        change_date(month, 0);
    });
    let create_from_header = move |_: MouseEvent| {
        let today = now();
        let own_shown_date = *own_date.peek();
        let shown_date = date.unwrap_or(own_shown_date);
        let shown_view = *calendar_view.peek();
        let is_today_in_view = is_same_period_of(today, shown_date, shown_view);
        let anchor_day = anchor_day_of(today, shown_date, is_today_in_view);
        active_editor.open_new_event(default_start_of(anchor_day));
    };
    let shortcut_views = views.clone();
    let handle_shortcut = move |key_event: KeyboardEvent| {
        if has_modifier_key(&key_event) {
            return;
        }
        // Keys typed in the dialog belong to the dialog.
        let is_dialog_open = active_editor.is_open;
        if *is_dialog_open.peek() {
            return;
        }
        let key = key_event.key().to_string().to_lowercase();
        if key == TODAY_SHORTCUT {
            key_event.prevent_default();
            go_to_today();
            return;
        }
        let Some(next_view) = shortcut_view_of(&key) else {
            return;
        };
        if !shortcut_views.contains(&next_view) {
            return;
        }
        key_event.prevent_default();
        calendar_view.set(next_view);
        direction.set(0);
    };
    let own_shown_date = own_date();
    let shown_date = date.unwrap_or(own_shown_date);
    let shown_view = calendar_view();
    let context = ViewContext {
        current_date: shown_date,
        can_open_day,
        fill_height,
        open_day: can_open_day.then_some(select_day),
        open_month: can_open_month.then_some(select_month),
        select_day,
        on_event_select: EventHandler::new(move |event: CalendarEvent| {
            active_editor.open_event(event)
        }),
        on_event_create: EventHandler::new(move |start: Moment| {
            active_editor.open_new_event(start)
        }),
    };
    let change_key = change_key_of(shown_date, shown_view);
    let events = list.events;
    rsx! {
        div {
            "data-slot": "event-calendar",
            onkeydown: handle_shortcut,
            class: root_class_of(fill_height),
            style: root_style_of(fill_height),
            CalendarDndProvider {
                CalendarHeader {
                    view: shown_view,
                    date: shown_date,
                    direction: direction(),
                    start: header_start,
                    on_previous: move |_| navigate(-1),
                    on_next: move |_| navigate(1),
                    on_today: move |_| go_to_today(),
                    if has_switcher {
                        ViewSwitcher {
                            views: views.clone(),
                            value: shown_view,
                            on_value_change: change_view,
                        }
                    }
                    NewEventButton { class: new_event_class, on_click: create_from_header }
                }
                ViewFrame { fill_height, change_key,
                    {view_of(shown_view, events(), context)}
                }
                EventDialog { editor: active_editor, color_options, color_legend }
            }
        }
    }
}
