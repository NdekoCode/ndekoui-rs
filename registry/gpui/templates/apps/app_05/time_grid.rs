use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{html, toast};

use super::data::{CALENDARS, NOW, TODAY};
use super::dates::{clock_of, date_of, long_date_of, short_weekday_of};
use super::dom::{focus_later, is_main_press, is_mouse, place_of};
use super::event_block::{EventBlock, place_style_of};
use super::model::{
    Event, FIRST_HOUR, HOUR_PX, LAST_HOUR, Placed, View, lay_out, minute_at, time_span_of, y_of,
};
use super::store::{Store, act};

fn day_button_look() -> Look {
    Look::new()
        .group("day")
        .flex()
        .h_12()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn date_look() -> Look {
    Look::new()
        .h_6()
        .min_w_6()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1p5()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn ghost_look() -> Look {
    Look::new()
        .border_color(theme().primary)
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .pointer_events_none()
        .absolute()
        .rounded(theme().radius_md)
        .border_1()
        .border_dashed()
        .px_1p5()
        .py_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn date_tone_of(is_today: bool) -> Look {
    if is_today {
        return Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground);
    }
    Look::new().text_color(theme().foreground)
}

fn column_tone_of(day: i32) -> Look {
    if day == TODAY {
        return Look::new().bg(theme().primary.opacity(0.03));
    }
    Look::new()
}

fn columns_style_of(days: usize) -> Look {
    Look::new().grid_cols(days as u16)
}

fn grid_height() -> f64 {
    f64::from(LAST_HOUR - FIRST_HOUR) * HOUR_PX
}

fn finish_drag(store: Store) {
    let mut origin = None;
    act(store, |agenda| origin = agenda.release());
    let is_writing = store.peek().is_writing;
    if is_writing {
        focus_later("[data-event-title]");
    }
    let Some(origin) = origin else {
        return;
    };
    let restore = {
        let store = store.clone();
        move |_: &ClickEvent| act(store, |agenda| agenda.restore(origin.clone()))
    };
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message(store.peek().message.clone(), options);
}

struct DayHeads {
    key: Key,
    store: Store,
    days: Vec<i32>,
}

component!(DayHeads);

impl DayHeads {
    #[track_caller]
    pub fn new(store: Store, days: Vec<i32>) -> Self {
        Self {
            key: Key::here(),
            store,
            days,
        }
    }
}

impl RenderOnce for DayHeads {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, days, .. } = self;

        let show_day = move |day: i32| {
            act(store, |agenda| {
                agenda.go_to(day);
                agenda.view = View::Day;
            });
        };
        let columns_style = columns_style_of(days.len());
        div()
            .look(Look::new().flex().flex_shrink_0().pr_2().pb_1())
            .child(div().look(Look::new().w(rems(3.5)).flex_shrink_0()))
            .child(
                div()
                    .look(cn([Look::new().grid().min_w_0().flex_1(), columns_style]))
                    .children(days.into_iter().map(|day| {
                        html::button()
                            .key(day)
                            .look(day_button_look())
                            .aria_label(format!("Show {}", long_date_of(day)))
                            .when(day == TODAY, |parent| parent.aria_current("date"))
                            .on_click({
                                let day = day.clone();
                                let show_day = show_day.clone();
                                move |_| show_day(day)
                            })
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(short_weekday_of(day)),
                            )
                            .child(
                                div()
                                    .look(cn([date_look(), date_tone_of(day == TODAY)]))
                                    .child(date_of(day).day.to_string()),
                            )
                    })),
            )
    }
}

struct Hours {
    key: Key,
}

component!(Hours);

impl Hours {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Hours {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().w(rems(3.5)).flex_shrink_0())
            .data("aria-hidden", true)
            .children((FIRST_HOUR + 1..LAST_HOUR).map(|hour| {
                div()
                    .id(hour.to_string())
                    .look(cn([
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .absolute()
                            .right_2p5()
                            .translate_y(relative(-0.5))
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                        Look::new().top(px(y_of(hour * 60) as f32)),
                    ]))
                    .child(clock_of(hour * 60))
            }))
    }
}

struct NowLine {
    key: Key,
}

component!(NowLine);

impl NowLine {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NowLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(cn([
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .left_0()
                    .right_0()
                    .z(10)
                    .flex()
                    .translate_y(relative(-0.5))
                    .items_center(),
                Look::new().top(px(y_of(NOW) as f32)),
            ]))
            .child(
                div().look(
                    Look::new()
                        .bg(theme().primary)
                        .ml_neg_1()
                        .size_2()
                        .rounded_full(),
                ),
            )
            .child(div().look(Look::new().bg(theme().primary).h_px().flex_1()))
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!("Now, {}", clock_of(NOW))),
            )
    }
}

struct Ghost {
    key: Key,
    event: Event,
}

component!(Ghost);

impl Ghost {
    #[track_caller]
    pub fn new(event: Event) -> Self {
        Self {
            key: Key::here(),
            event,
        }
    }
}

impl RenderOnce for Ghost {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { event, .. } = self;

        let span = time_span_of(&event);
        let placed = Placed {
            event,
            column: 0,
            columns: 1,
        };
        div()
            .look(cn([ghost_look(), place_style_of(&placed)]))
            .child(span)
    }
}

struct DayColumn {
    key: Key,
    store: Store,
    day: i32,
}

component!(DayColumn);

impl DayColumn {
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

impl RenderOnce for DayColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, day, .. } = self;

        let placed = lay_out(&store.read().events_on(day));
        let creating = store.read().creating_on(day);
        let press = {
            let day = day.clone();
            let store = store.clone();
            move |event: PointerEvent| {
                let can_create = is_main_press(&event) && is_mouse(&event);
                if !can_create {
                    return;
                }
                let minute = minute_at(event.element_coordinates().y);
                let (x, y) = place_of(&event);
                act(store, |agenda| agenda.press_empty(day, minute, x, y));
            }
        };
        html::tag()
            .look(cn([
                Look::new()
                    .relative()
                    .h_full()
                    .min_w_0()
                    .shadow_css(&[BoxShadow::new(px(-1.0), px(0.0), theme().border)]),
                column_tone_of(day),
            ]))
            .role(Role::Group)
            .aria_label(long_date_of(day))
            .on_pointer_down(press)
            .when(day == TODAY, |parent| parent.child(NowLine::new()))
            .children(placed.into_iter().map(|placed| {
                EventBlock::new(store, placed.clone()).key(placed.event.id.to_string())
            }))
            .when_some(creating, |parent, event| parent.child(Ghost::new(event)))
    }
}

pub struct TimeGrid {
    key: Key,
    store: Store,
}

component!(TimeGrid);

#[allow(dead_code)]
impl TimeGrid {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for TimeGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let measured = use_measured_size(window, cx);
        let days = store.read().days();
        let count = days.len();
        let is_dragging = store.read().drag.is_some();
        let move_pointer = {
            let count = count.clone();
            let measured = measured.clone();
            let store = store.clone();
            move |event: PointerEvent| {
                if store.peek().drag.is_none() {
                    return;
                }
                let (x, y) = place_of(&event);
                let width = measured.size().map_or(0.0, |size| size.width);
                let day_width = width / count as f64;
                let mut begins = false;
                act(store, |agenda| begins = agenda.drag_to(x, y, day_width));
                if begins {
                    focus_later("[data-time-panel]");
                }
            }
        };
        let lift_pointer = {
            let store = store.clone();
            move |_: PointerEvent| {
                if store.peek().is_creating() {
                    start_timeout(
                        {
                            let store = store.clone();
                            move || finish_drag(store)
                        },
                        0,
                    );
                    return;
                }
                finish_drag(store);
            }
        };
        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                let drops_drag =
                    html::key_of(&event) == WebKey::Escape && store.peek().drag.is_some();
                if drops_drag {
                    act(store, |agenda| agenda.cancel_drag());
                }
            }
        };
        html::tag()
            .look(Look::new().flex().min_h_0().min_w_0().flex_1().flex_col())
            .data("time-panel", true)
            .tabindex(-1)
            .on_key_down(press)
            .child(DayHeads::new(store, days.clone()))
            .child(
                div()
                    .look(Look::new().min_h_0().flex_1().overflow_y_scroll().pr_2())
                    .child(
                        div()
                            .look(cn([
                                Look::new().flex().pb_4(),
                                Look::new().h(px((grid_height() + 16.0) as f32)),
                            ]))
                            .child(Hours::new())
                            .child(
                                html::tag()
                                    .look(cn([
                                        Look::new()
                                            .relative()
                                            .grid()
                                            .min_w_0()
                                            .flex_1()
                                            .select_none()
                                            .when_data("dragging", |look| look.cursor_grabbing()),
                                        columns_style_of(count),
                                    ]))
                                    .data("time-grid", true)
                                    .data("dragging", is_dragging)
                                    .data("dragging=true", is_dragging)
                                    .captures_pointer(true)
                                    .on_pointer_move(move_pointer)
                                    .on_pointer_up(lift_pointer)
                                    .on_pointer_cancel({
                                        let store = store.clone();
                                        move |_| act(store, |agenda| agenda.cancel_drag())
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .pointer_events_none()
                                                    .absolute()
                                                    .inset_0(),
                                            )
                                            .data("aria-hidden", true)
                                            .children((FIRST_HOUR..LAST_HOUR).map(|hour| {
                                                div().id(hour.to_string()).look(cn([
                                                    Look::new()
                                                        .bg(theme().border.opacity(0.7))
                                                        .absolute()
                                                        .left_0()
                                                        .right_0()
                                                        .h_px(),
                                                    Look::new().top(px(y_of(hour * 60) as f32)),
                                                ]))
                                            })),
                                    )
                                    .children(
                                        days.into_iter()
                                            .map(|day| DayColumn::new(store).key(day).day(day)),
                                    )
                                    .child(measured.probe()),
                            ),
                    ),
            )
    }
}

pub fn calendar_dot_of(calendar: usize) -> Look {
    Look::new().bg(css_color(CALENDARS[calendar].color))
}
