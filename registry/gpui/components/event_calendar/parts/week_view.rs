use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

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

fn week_columns_look() -> Look {
    Look::new().grid().grid_columns(&[
        Track::Rem(3.5),
        Track::Fr(1.0),
        Track::Fr(1.0),
        Track::Fr(1.0),
        Track::Fr(1.0),
        Track::Fr(1.0),
        Track::Fr(1.0),
        Track::Fr(1.0),
    ])
}

fn sticky_gutter_look() -> Look {
    Look::new().bg(theme().card).sticky().left_0().z(20)
}

fn all_day_row_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[
            Track::Rem(3.5),
            Track::Fr(1.0),
            Track::Fr(1.0),
            Track::Fr(1.0),
            Track::Fr(1.0),
            Track::Fr(1.0),
            Track::Fr(1.0),
            Track::Fr(1.0),
        ])
        .hairline_t()
        .border_color(theme().border)
}

fn all_day_label_look() -> Look {
    Look::new()
        .bg(theme().card)
        .sticky()
        .left_0()
        .z(20)
        .hairline_r()
        .border_color(theme().border)
        .text_color(theme().muted_foreground)
        .flex()
        .items_end()
        .justify_end()
        .pr_2()
        .pb_2()
        .text_size(px(10.0))
        .at_container(px(768.0), |look| look.text_xs().line_height(rems(1.0)))
}

fn hour_gutter_look() -> Look {
    Look::new()
        .bg(theme().card)
        .sticky()
        .left_0()
        .z(20)
        .hairline_r()
        .border_color(theme().border)
}

fn day_number_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(13.0))
        .tabular()
        .group_data("day", "today", |look| {
            look.bg(theme().primary)
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme().primary_foreground)
        })
}

fn day_heading_content(day: Moment) -> Roots {
    let weekday = short_weekday_name(day);
    let number = day_number(day);
    Roots::new()
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(weekday),
        )
        .child(div().look(day_number_look()).child(number))
}

fn day_heading(day: Moment, on_day_select: Option<EventHandler<Moment>>) -> AnyElement {
    let is_today_column = is_today(day);
    let today = flag_of(is_today_column);
    let key = day.to_string();
    let Some(on_day_select) = on_day_select else {
        return div()
            .id(key)
            .look(
                Look::new()
                    .group("day")
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_1p5()
                    .py_2(),
            )
            .data("today", today.is_some())
            .children(day_heading_content(day))
            .into_any_element();
    };
    let label = weekday_month_day(day);
    div()
        .id(key)
        .look(Look::new().flex().justify_center().py_1p5())
        .child(
            html::button()
                .look(
                    Look::new()
                        .group("day")
                        .flex()
                        .cursor_pointer()
                        .items_center()
                        .gap_1p5()
                        .rounded(theme().radius_md)
                        .px_1p5()
                        .py_0p5()
                        .transition(Moves::COLORS, 150, Curve::Default)
                        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
                        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                )
                .data("today", today.is_some())
                .aria_label(label)
                .when_some(aria_current_date_of(is_today_column), |parent, text| {
                    parent.aria_current(text)
                })
                .on_click({
                    let day = day.clone();
                    move |_| on_day_select.call(day)
                })
                .children(day_heading_content(day)),
        )
        .into_any_element()
}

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

fn all_day_item(
    event: CalendarEvent,
    day: Moment,
    shows_title: bool,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let is_first_day = is_same_day(day, event.start);
    let is_last_day = is_same_day(day, event.end);
    let on_click = event_click(on_event_select, event.clone());
    let key = format!("spanning-{}", event.id);
    if shows_title {
        return EventItem::new(event.clone(), CalendarView::Month)
            .key(key)
            .on_click(move |event| on_click.call(event))
            .is_first_day(is_first_day)
            .is_last_day(is_last_day)
            .content(MonthContent::Title)
            .into_any_element();
    }
    EventItem::new(event.clone(), CalendarView::Month)
        .key(key)
        .on_click(move |event| on_click.call(event))
        .tab_index(-1)
        .is_first_day(is_first_day)
        .is_last_day(is_last_day)
        .content(MonthContent::HiddenTitle)
        .into_any_element()
}

fn all_day_cell(
    day: Moment,
    is_first_column: bool,
    week_start: Moment,
    events: &[CalendarEvent],
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let day_events = events
        .iter()
        .filter(|event| occurs_on_day(event, day))
        .cloned()
        .collect::<Vec<CalendarEvent>>();
    let shows_title_flags = day_events
        .iter()
        .map(|event| shows_title_on(event, day, is_first_column, week_start))
        .collect::<Vec<bool>>();
    let key = day.to_string();
    div()
        .id(key)
        .look(
            Look::new()
                .hairline_r()
                .border_color(theme().border)
                .relative()
                .p_1()
                .last(|look| look.border_r_0()),
        )
        .children(day_events.into_iter().enumerate().map(|(index, event)| {
            all_day_item(
                event,
                day,
                shows_title_flags[index],
                on_event_select.clone(),
            )
        }))
        .into_any_element()
}

fn week_time_position_of(minute: Option<Moment>, current_date: Moment, day: Moment) -> Option<f64> {
    let now = minute?;
    if !is_today(day) {
        return None;
    }
    if !is_now_in_view(now, current_date, CalendarView::Week) {
        return None;
    }
    Some(current_time_position_of(now))
}

#[derive(Clone)]
struct WeekContext {
    current_date: Moment,
    minute: Option<Moment>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
}

fn day_column(
    day: Moment,
    hours: &[Moment],
    events: &[CalendarEvent],
    context: WeekContext,
) -> AnyElement {
    let is_today_column = is_today(day);
    let timed_events = events
        .iter()
        .filter(|event| !is_multi_day_event(event))
        .filter(|event| occurs_on_day(event, day))
        .cloned()
        .collect::<Vec<CalendarEvent>>();
    let placed = position_timed_events(&timed_events, day);
    let time_position = week_time_position_of(context.minute, context.current_date, day);
    let key = day.to_string();
    div()
        .id(key)
        .look(
            Look::new()
                .hairline_r()
                .border_color(theme().border)
                .relative()
                .last(|look| look.border_r_0())
                .when_data("today", |look| look.bg(theme().primary.opacity(0.025))),
        )
        .data("today", flag_of(is_today_column).is_some())
        .children(positioned_events(
            placed,
            CalendarView::Week,
            context.on_event_select.clone(),
        ))
        .when_some(time_position, |parent, position| {
            parent.child(current_time_line(position))
        })
        .children(quarter_slots(day, hours, context.on_event_create.clone()))
        .into_any_element()
}

pub struct WeekView {
    key: Key,
    current_date: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
    on_day_select: Option<EventHandler<Moment>>,
}

component!(WeekView);

#[allow(dead_code)]
impl WeekView {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self {
            key: Key::here(),
            current_date: 0,
            events,
            on_event_select: Callback::new(|_| {}),
            on_event_create: Callback::new(|_| {}),
            on_day_select: None,
        }
    }

    pub fn current_date(mut self, current_date: Moment) -> Self {
        self.current_date = current_date;
        self
    }

    pub fn on_event_select(mut self, on_event_select: impl Fn(CalendarEvent) + 'static) -> Self {
        self.on_event_select = Callback::new(on_event_select);
        self
    }

    pub fn on_event_create(mut self, on_event_create: impl Fn(Moment) + 'static) -> Self {
        self.on_event_create = Callback::new(on_event_create);
        self
    }

    pub fn on_day_select(mut self, on_day_select: impl Fn(Moment) + 'static) -> Self {
        self.on_day_select = Some(Callback::new(on_day_select));
        self
    }
}

impl RenderOnce for WeekView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            current_date,
            events,
            on_event_select,
            on_event_create,
            on_day_select,
            ..
        } = self;

        let minute = use_current_minute(window, cx);
        let days = week_days_of(current_date);
        let week_start = days[0];
        let label = format!("Week of {}", long_month_day(week_start));
        let hours = hours_of_day(current_date);
        let all_day_events = events
            .iter()
            .filter(|event| is_multi_day_event(event))
            .filter(|event| days.iter().any(|day| occurs_on_day(event, *day)))
            .cloned()
            .collect::<Vec<CalendarEvent>>();
        let show_all_day_section = !all_day_events.is_empty();
        let context = WeekContext {
            current_date,
            minute: minute(),
            on_event_select: on_event_select.clone(),
            on_event_create,
        };
        html::tag()
            .look(Look::new().flex().min_h_0().flex_1().flex_col())
            .data("slot=week-view", true)
            .child(
                TimeGridScroller::new().label(label).child(
                    div()
                        .look(
                            Look::new()
                                .min_w(rems(42.0))
                                .at_container(px(768.0), |look| look.min_w_0()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().card)
                                        .hairline_b()
                                        .border_color(theme().border)
                                        .sticky()
                                        .top_0()
                                        .z(30),
                                )
                                .child(
                                    div()
                                        .look(week_columns_look())
                                        .child(div().look(sticky_gutter_look()))
                                        .children(
                                            days.iter()
                                                .copied()
                                                .map(|day| day_heading(day, on_day_select.clone())),
                                        ),
                                )
                                .when(show_all_day_section, |parent| {
                                    parent.child(
                                        div()
                                            .look(all_day_row_look())
                                            .child(
                                                div().look(all_day_label_look()).child("All day"),
                                            )
                                            .children(days.iter().copied().enumerate().map(
                                                |(day_index, day)| {
                                                    all_day_cell(
                                                        day,
                                                        day_index == 0,
                                                        week_start,
                                                        &all_day_events,
                                                        on_event_select.clone(),
                                                    )
                                                },
                                            )),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .look(week_columns_look())
                                .child(div().look(hour_gutter_look()).children(hour_labels(&hours)))
                                .children(
                                    days.iter().copied().map(|day| {
                                        day_column(day, &hours, &events, context.clone())
                                    }),
                                ),
                        ),
                ),
            )
    }
}
