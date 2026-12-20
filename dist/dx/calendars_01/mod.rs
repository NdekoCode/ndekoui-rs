pub mod calendar_sidebar;
pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::icons::MenuIcon;

use crate::components::calendars_01::parts::calendar_time::{Moment, day_of, now};
use crate::components::calendars_01::parts::index::{
    CalendarEvent, EventCalendar, EventList, default_start_of, use_event_editor, use_event_list,
};
use crate::components::calendars_01::parts::types::EventColor;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::calendar_sidebar::CalendarSidebar;
use self::data::{CALENDARS, build_calendar_events};

fn is_shown_in(event: &CalendarEvent, hidden_colors: &[EventColor]) -> bool {
    !hidden_colors.contains(&event.color)
}

fn shown_events_of(events: &[CalendarEvent], hidden_colors: &[EventColor]) -> Vec<CalendarEvent> {
    let shown = events
        .iter()
        .filter(|event| is_shown_in(event, hidden_colors));
    shown.cloned().collect()
}

/// Shows the calendar of `color` again, so an event saved in it stays in sight.
fn show_calendar_of(mut hidden_colors: Signal<Vec<EventColor>>, color: EventColor) {
    hidden_colors
        .write()
        .retain(|hidden_color| *hidden_color != color);
}

fn toggle_color(hidden_colors: &mut Vec<EventColor>, color: EventColor) {
    if hidden_colors.contains(&color) {
        hidden_colors.retain(|hidden_color| *hidden_color != color);
        return;
    }
    hidden_colors.push(color);
}

/// A calendar app: a sidebar with a new event button, a month that moves the
/// calendar and the calendars that filter it, beside a full-height event
/// calendar. On a narrow screen the sidebar opens in a sheet.
#[component]
pub fn Calendars01() -> Element {
    let list = use_event_list(build_calendar_events);
    let mut date = use_signal(now);
    let mut shown_month = use_signal(|| day_of(now()).start_of_month());
    let mut hidden_colors = use_signal(Vec::<EventColor>::new);
    let mut is_sidebar_open = use_signal(|| false);
    let all_events = list.events;
    let shown = use_memo(move || {
        let hidden = hidden_colors();
        let events = all_events.read();
        shown_events_of(&events, &hidden)
    });
    let shown_events = use_hook(|| ReadSignal::from(shown));
    let add = list.add;
    let update = list.update;
    let add_and_show = use_callback(move |event: CalendarEvent| {
        let color = event.color;
        add.call(event);
        show_calendar_of(hidden_colors, color);
    });
    let update_and_show = use_callback(move |event: CalendarEvent| {
        let color = event.color;
        update.call(event);
        show_calendar_of(hidden_colors, color);
    });
    let shown_list = EventList {
        events: shown_events,
        add: add_and_show,
        update: update_and_show,
        delete: list.delete,
    };
    let editor = use_event_editor(shown_list);
    let mut change_date = move |next_date: Moment| {
        date.set(next_date);
        let next_day = day_of(next_date);
        let is_in_shown_month = next_day.is_same_month(*shown_month.peek());
        if !is_in_shown_month {
            shown_month.set(next_day.start_of_month());
        }
    };
    let change_shown_month = move |month: CalendarDate| shown_month.set(month);
    let pick_day = move |day: Moment| {
        change_date(day);
        is_sidebar_open.set(false);
    };
    let toggle_calendar = move |color: EventColor| {
        toggle_color(&mut hidden_colors.write(), color);
    };
    let show_all_calendars = move |_: ()| hidden_colors.set(Vec::new());
    let create_event = move |_: ()| {
        is_sidebar_open.set(false);
        let start = default_start_of(*date.peek());
        editor.open_new_event(start);
    };
    // Drawn twice, in the aside and in the sheet.
    let sidebar = move || {
        rsx! {
            CalendarSidebar {
                events: shown_events(),
                date: date(),
                shown_month: shown_month(),
                on_shown_month_change: change_shown_month,
                on_pick_day: pick_day,
                calendars: CALENDARS,
                hidden_colors: hidden_colors(),
                on_toggle_calendar: toggle_calendar,
                on_show_all_calendars: show_all_calendars,
                on_create: create_event,
            }
        }
    };
    let sidebar_toggle = rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Icon,
            class: "lg:hidden",
            aria_label: "Open calendars",
            onclick: move |_| is_sidebar_open.set(true),
            MenuIcon {}
        }
    };
    rsx! {
        div { class: "bg-sidebar text-foreground flex h-dvh min-h-0 w-full gap-2 p-2",
            aside {
                aria_label: "Calendars",
                class: "hidden w-64 shrink-0 overflow-y-auto px-1 py-2 lg:block",
                {sidebar()}
            }
            Sheet {
                open: is_sidebar_open(),
                on_open_change: move |open: bool| is_sidebar_open.set(open),
                SheetContent { side: SheetSide::Left, class: "bg-sidebar w-80 p-4 pt-12",
                    SheetTitle { class: "sr-only", "Calendars" }
                    {sidebar()}
                }
            }
            main { class: "flex min-w-0 flex-1 flex-col",
                EventCalendar {
                    list: shown_list,
                    fill_height: true,
                    editor,
                    date: date(),
                    on_date_change: change_date,
                    color_options: CALENDARS,
                    color_legend: "Calendar",
                    header_start: sidebar_toggle,
                    new_event_class: "lg:hidden",
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
