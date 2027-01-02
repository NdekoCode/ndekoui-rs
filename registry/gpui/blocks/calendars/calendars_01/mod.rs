pub mod calendar_sidebar;
pub mod data;

use gpui::Role;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;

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

fn show_calendar_of(hidden_colors: Signal<Vec<EventColor>>, color: EventColor) {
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

pub struct Calendars01 {
    key: Key,
}

component!(Calendars01);
ndekoui_gpui::default_new!(Calendars01);

#[allow(dead_code)]
impl Calendars01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Calendars01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list = use_event_list(window, cx, build_calendar_events);
        let date = use_signal(window, cx, now);
        let shown_month = use_signal(window, cx, || day_of(now()).start_of_month());
        let hidden_colors = use_signal(window, cx, Vec::<EventColor>::new);
        let is_sidebar_open = use_signal(window, cx, || false);
        let all_events = list.events;
        let shown = use_memo(window, cx, {
            let hidden_colors = hidden_colors.clone();
            move || {
                let hidden = hidden_colors();
                let events = all_events.read();
                shown_events_of(&events, &hidden)
            }
        });
        let shown_events = use_hook(window, cx, || ReadSignal::from(shown));
        let add = list.add.clone();
        let update = list.update.clone();
        let add_and_show = use_callback(window, cx, {
            let hidden_colors = hidden_colors.clone();
            move |event: CalendarEvent| {
                let color = event.color;
                add.call(event);
                show_calendar_of(hidden_colors, color);
            }
        });
        let update_and_show = use_callback(window, cx, {
            let hidden_colors = hidden_colors.clone();
            move |event: CalendarEvent| {
                let color = event.color;
                update.call(event);
                show_calendar_of(hidden_colors, color);
            }
        });
        let shown_list = EventList {
            events: shown_events,
            add: add_and_show,
            update: update_and_show,
            delete: list.delete.clone(),
        };
        let editor = use_event_editor(window, cx, shown_list.clone());
        let change_date = {
            let date = date.clone();
            let shown_month = shown_month.clone();
            move |next_date: Moment| {
                date.set(next_date);
                let next_day = day_of(next_date);
                let is_in_shown_month = next_day.is_same_month(*shown_month.peek());
                if !is_in_shown_month {
                    shown_month.set(next_day.start_of_month());
                }
            }
        };
        let change_shown_month = {
            let shown_month = shown_month.clone();
            move |month: CalendarDate| shown_month.set(month)
        };
        let pick_day = {
            let change_date = change_date.clone();
            let is_sidebar_open = is_sidebar_open.clone();
            move |day: Moment| {
                change_date(day);
                is_sidebar_open.set(false);
            }
        };
        let toggle_calendar = {
            let hidden_colors = hidden_colors.clone();
            move |color: EventColor| {
                toggle_color(&mut hidden_colors.write(), color);
            }
        };
        let show_all_calendars = {
            let hidden_colors = hidden_colors.clone();
            move |_: ()| hidden_colors.set(Vec::new())
        };
        let create_event = {
            let date = date.clone();
            let editor = editor.clone();
            let is_sidebar_open = is_sidebar_open.clone();
            move |_: ()| {
                is_sidebar_open.set(false);
                let start = default_start_of(*date.peek());
                editor.open_new_event(start);
            }
        };
        let sidebar = {
            let date = date.clone();
            move || {
                CalendarSidebar::new(shown_events(), shown_month(), CALENDARS, hidden_colors())
                    .date(date())
                    .on_shown_month_change(change_shown_month)
                    .on_pick_day(pick_day)
                    .on_toggle_calendar(toggle_calendar)
                    .on_show_all_calendars(show_all_calendars)
                    .on_create(create_event.clone())
                    .into_any_element()
            }
        };
        let sidebar_toggle = Button::new()
            .look(Look::new().lg(|look| look.hidden()))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .aria_label("Open calendars")
            .on_click({
                let is_sidebar_open = is_sidebar_open.clone();
                move |_| is_sidebar_open.set(true)
            })
            .child(MenuIcon::new())
            .into_any_element();
        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .h(vh(100.0))
                    .min_h_0()
                    .w_full()
                    .gap_2()
                    .p_2(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .w_64()
                            .flex_shrink_0()
                            .overflow_y_scroll()
                            .px_1()
                            .py_2()
                            .lg(|look| look.block()),
                    )
                    .role(Role::Complementary)
                    .aria_label("Calendars")
                    .child(sidebar()),
            )
            .child(
                Sheet::new()
                    .open(is_sidebar_open())
                    .on_open_change(move |open: bool| is_sidebar_open.set(open))
                    .child(
                        SheetContent::new()
                            .look(Look::new().bg(theme().sidebar).w_80().p_4().pt_12())
                            .side(SheetSide::Left)
                            .child(
                                SheetTitle::new()
                                    .look(Look::new().sr_only())
                                    .child("Calendars"),
                            )
                            .child(sidebar()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .role(Role::Main)
                    .child(
                        EventCalendar::new(shown_list)
                            .fill_height(true)
                            .editor(editor)
                            .date(date())
                            .on_date_change(change_date)
                            .color_options(CALENDARS)
                            .color_legend("Calendar")
                            .header_start(sidebar_toggle)
                            .new_event_look(Look::new().lg(|look| look.hidden())),
                    ),
            )
    }
}
