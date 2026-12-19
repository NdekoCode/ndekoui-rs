pub mod calendar_sidebar;
pub mod data;

use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::icons::MenuIcon;

use crate::components::event_calendar::parts::calendar_time::{Moment, day_of, now};
use crate::components::event_calendar::parts::index::{
    CalendarEvent, EventCalendar, EventList, default_start_of, use_event_editor, use_event_list,
};
use crate::components::event_calendar::parts::types::EventColor;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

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
fn show_calendar_of(hidden_colors: RwSignal<Vec<EventColor>>, color: EventColor) {
    hidden_colors.update(|hidden| hidden.retain(|hidden_color| *hidden_color != color));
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
pub fn Calendars01() -> impl IntoView {
    let list = use_event_list(build_calendar_events);
    let date = RwSignal::new(now());
    let shown_month = RwSignal::new(day_of(now()).start_of_month());
    let hidden_colors = RwSignal::new(Vec::<EventColor>::new());
    let is_sidebar_open = RwSignal::new(false);
    let shown_events = Memo::new(move |_| {
        let hidden = hidden_colors.get();
        list.events.with(|events| shown_events_of(events, &hidden))
    });
    let add_and_show = Callback::new(move |event: CalendarEvent| {
        let color = event.color;
        list.add.run(event);
        show_calendar_of(hidden_colors, color);
    });
    let update_and_show = Callback::new(move |event: CalendarEvent| {
        let color = event.color;
        list.update.run(event);
        show_calendar_of(hidden_colors, color);
    });
    let shown_list = EventList {
        events: shown_events.into(),
        add: add_and_show,
        update: update_and_show,
        delete: list.delete,
    };
    let editor = use_event_editor(shown_list);
    let change_date = Callback::new(move |next_date: Moment| {
        date.set(next_date);
        let next_day = day_of(next_date);
        let is_in_shown_month = next_day.is_same_month(shown_month.get_untracked());
        if !is_in_shown_month {
            shown_month.set(next_day.start_of_month());
        }
    });
    let change_shown_month = Callback::new(move |month: CalendarDate| shown_month.set(month));
    let pick_day = Callback::new(move |day: Moment| {
        change_date.run(day);
        is_sidebar_open.set(false);
    });
    let toggle_calendar = Callback::new(move |color: EventColor| {
        hidden_colors.update(|hidden| toggle_color(hidden, color));
    });
    let show_all_calendars = Callback::new(move |()| hidden_colors.set(Vec::new()));
    let create_event = Callback::new(move |()| {
        is_sidebar_open.set(false);
        let start = default_start_of(date.get_untracked());
        editor.open_new_event(start);
    });
    let change_sidebar = Callback::new(move |open: bool| is_sidebar_open.set(open));
    // Drawn twice, in the aside and in the sheet, each time where it is placed.
    let sidebar = move || {
        view! {
            <CalendarSidebar
                events=shown_events
                date=date
                shown_month=shown_month
                on_shown_month_change=change_shown_month
                on_pick_day=pick_day
                calendars=CALENDARS
                hidden_colors=hidden_colors
                on_toggle_calendar=toggle_calendar
                on_show_all_calendars=show_all_calendars
                on_create=create_event
            />
        }
    };
    let sidebar_toggle = move || {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="lg:hidden"
                attr:aria-label="Open calendars"
                on_click=move |_| is_sidebar_open.set(true)
            >
                <MenuIcon />
            </Button>
        }
    };
    view! {
        <div class="bg-sidebar text-foreground flex h-dvh min-h-0 w-full gap-2 p-2">
            <aside
                aria-label="Calendars"
                class="hidden w-64 shrink-0 overflow-y-auto px-1 py-2 lg:block"
            >
                {sidebar}
            </aside>
            <Sheet open=is_sidebar_open on_open_change=change_sidebar>
                <SheetContent side=SheetSide::Left class="bg-sidebar w-80 p-4 pt-12">
                    <SheetTitle class="sr-only">"Calendars"</SheetTitle>
                    {sidebar}
                </SheetContent>
            </Sheet>
            <main class="flex min-w-0 flex-1 flex-col">
                <EventCalendar
                    list=shown_list
                    fill_height=true
                    editor=editor
                    date=date
                    on_date_change=change_date
                    color_options=CALENDARS
                    color_legend="Calendar"
                    header_start=sidebar_toggle
                    new_event_class="lg:hidden"
                />
            </main>
        </div>
    }
}
