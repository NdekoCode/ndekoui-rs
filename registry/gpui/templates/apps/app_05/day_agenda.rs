use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::MapPinIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverTrigger};

use super::data::{CALENDARS, TODAY};
use super::dates::{clock_of, date_of, long_date_of, short_weekday_of};
use super::event_details::EventDetails;
use super::model::Event;
use super::store::{Store, act};

fn strip_day_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h(rems(3.5))
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_0p5()
        .rounded(theme().radius_xl)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.97))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .min_h(rems(3.5))
        .w_full()
        .cursor_pointer()
        .items_stretch()
        .gap_3()
        .rounded(theme().radius_xl)
        .px_2()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

const DAYS_AHEAD: i32 = 7;

fn strip_tone_of(is_chosen: bool, is_today: bool) -> Look {
    match (is_chosen, is_today) {
        (true, _) => Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground),
        (false, true) => Look::new()
            .text_color(theme().primary_ink)
            .bg(theme().primary.opacity(0.1)),
        (false, false) => Look::new().hover(|look| look.bg(theme().foreground.opacity(0.05))),
    }
}

fn heading_of(day: i32) -> String {
    let date = long_date_of(day);
    match day - TODAY {
        0 => format!("Today, {date}"),
        1 => format!("Tomorrow, {date}"),
        _ => date,
    }
}

struct AgendaRow {
    key: Key,
    store: Store,
    event: Event,
}

component!(AgendaRow);

impl AgendaRow {
    #[track_caller]
    pub fn new(store: Store, event: Event) -> Self {
        Self {
            key: Key::here(),
            store,
            event,
        }
    }
}

impl RenderOnce for AgendaRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, event, .. } = self;

        let id = event.id;
        let is_open = store.read().open == Some(id);
        let color = CALENDARS[event.calendar].color;
        let change = {
            let store = store.clone();
            move |(is_open, _): (bool, OpenChangeReason)| {
                act(store, |agenda| agenda.set_open(id, is_open));
            }
        };
        div().child(
            Popover::new()
                .open(is_open)
                .on_open_change(change)
                .child(
                    PopoverTrigger::new()
                        .look(row_look())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .w_10()
                                        .flex_shrink_0()
                                        .flex_col()
                                        .text_xs()
                                        .line_height(rems(1.25))
                                        .tabular(),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().foreground))
                                        .child(clock_of(event.start)),
                                )
                                .child(div().child(clock_of(event.end))),
                        )
                        .child(
                            div()
                                .look(cn([
                                    Look::new().w_1().flex_shrink_0().rounded_full(),
                                    Look::new().bg(css_color(color)),
                                ]))
                                .data("aria-hidden", true),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .truncate()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(event.title.clone()),
                                )
                                .when(!event.place.is_empty(), |parent| {
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .min_w_0()
                                                    .items_center()
                                                    .gap_1()
                                                    .text_xs()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child(
                                                MapPinIcon::new()
                                                    .look(Look::new().size_3().flex_shrink_0()),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().truncate())
                                                    .child(event.place.clone()),
                                            ),
                                    )
                                }),
                        ),
                )
                .child(EventDetails::new(store, event)),
        )
    }
}

struct AgendaDay {
    key: Key,
    store: Store,
    day: i32,
}

component!(AgendaDay);

impl AgendaDay {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            day: 0,
        }
    }

    pub fn day(mut self, day: i32) -> Self {
        self.day = day;
        self
    }
}

impl RenderOnce for AgendaDay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, day, .. } = self;

        let events = store.read().events_on(day);
        div()
            .look(Look::new().flex().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().muted_foreground)
                            .sticky()
                            .top_0()
                            .z(10)
                            .px_2()
                            .py_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(heading_of(day)),
            )
            .map(|parent| {
                if events.is_empty() {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_2()
                                    .py_2()
                                    .text_size(px(13.0)),
                            )
                            .child("Nothing planned."),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .role(Role::List)
                        .children(events.into_iter().map(|event| {
                            AgendaRow::new(store, event.clone()).key(event.id.to_string())
                        })),
                )
            })
    }
}

pub struct DayAgenda {
    key: Key,
    store: Store,
}

component!(DayAgenda);

#[allow(dead_code)]
impl DayAgenda {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for DayAgenda {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let agenda = store.read();
        let first = agenda.day;
        div()
            .look(Look::new().flex().min_h_0().flex_1().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .flex_shrink_0()
                            .grid_cols(7)
                            .gap_0p5()
                            .px_2()
                            .pb_2(),
                    )
                    .role(Role::Group)
                    .aria_label("Days of this week")
                    .children(agenda.week().into_iter().map(|day| {
                        html::button()
                            .key(day)
                            .look(cn([
                                strip_day_look(),
                                strip_tone_of(day == first, day == TODAY),
                            ]))
                            .aria_label(long_date_of(day))
                            .aria_pressed(day == first)
                            .on_click({
                                let day = day.clone();
                                let store = store.clone();
                                move |_| act(store, |agenda| agenda.go_to(day))
                            })
                            .child(div().child(short_weekday_of(day)))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(15.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(date_of(day).day.to_string()),
                            )
                            .when(agenda.has_events_on(day), |parent| {
                                parent.child(
                                    div().look(
                                        Look::new()
                                            .absolute()
                                            .bottom_1()
                                            .size_1()
                                            .rounded_full()
                                            .using(|look, vars| look.bg(vars.current()))
                                            .opacity(0.6),
                                    ),
                                )
                            })
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_3()
                            .overflow_y_scroll()
                            .px_2()
                            .pb_6(),
                    )
                    .children(
                        (first..first + DAYS_AHEAD)
                            .map(|day| AgendaDay::new(store).key(day).day(day)),
                    ),
            )
    }
}
