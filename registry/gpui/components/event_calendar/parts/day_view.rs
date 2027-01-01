use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::calendar_time::{Moment, is_same_day, weekday_month_day};
use super::event_item::{EventItem, MonthContent, event_click};
use super::time_grid::{
    TimeGridScroller, current_time_line, hour_labels, hours_of_day, positioned_events,
    quarter_slots,
};
use super::types::{CalendarEvent, CalendarView};
use super::use_current_time_indicator::{
    current_time_position_of, is_now_in_view, use_current_minute,
};
use super::utils::{is_multi_day_event, occurs_on_day, position_timed_events};

fn day_columns_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(3.5), Track::Fr(1.0)])
}

fn all_day_row_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(3.5), Track::Fr(1.0)])
        .bg(theme().card)
        .hairline_b()
        .border_color(theme().border)
        .sticky()
        .top_0()
        .z(30)
}

fn all_day_label_look() -> Look {
    Look::new()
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

fn all_day_item(
    event: CalendarEvent,
    current_date: Moment,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let is_first_day = is_same_day(current_date, event.start);
    let is_last_day = is_same_day(current_date, event.end);
    let on_click = event_click(on_event_select, event.clone());
    let key = format!("spanning-{}", event.id);
    EventItem::new(event.clone(), CalendarView::Month)
        .key(key)
        .on_click(move |event| on_click.call(event))
        .is_first_day(is_first_day)
        .is_last_day(is_last_day)
        .content(MonthContent::Title)
        .into_any_element()
}

fn all_day_band(
    current_date: Moment,
    all_day_events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    div()
        .look(all_day_row_look())
        .child(div().look(all_day_label_look()).child("All day"))
        .child(
            div().look(Look::new().relative().p_1()).children(
                all_day_events
                    .into_iter()
                    .map(|event| all_day_item(event, current_date, on_event_select.clone())),
            ),
        )
        .into_any_element()
}

fn day_time_position_of(minute: Option<Moment>, current_date: Moment) -> Option<f64> {
    let now = minute?;
    if !is_now_in_view(now, current_date, CalendarView::Day) {
        return None;
    }
    Some(current_time_position_of(now))
}

pub struct DayView {
    key: Key,
    current_date: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
}

component!(DayView);

#[allow(dead_code)]
impl DayView {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self {
            key: Key::here(),
            current_date: 0,
            events,
            on_event_select: Callback::new(|_| {}),
            on_event_create: Callback::new(|_| {}),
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
}

impl RenderOnce for DayView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            current_date,
            events,
            on_event_select,
            on_event_create,
            ..
        } = self;

        let minute = use_current_minute(window, cx);
        let label = weekday_month_day(current_date);
        let hours = hours_of_day(current_date);
        let day_events = events
            .into_iter()
            .filter(|event| occurs_on_day(event, current_date))
            .collect::<Vec<CalendarEvent>>();
        let (all_day_events, timed_events): (Vec<CalendarEvent>, Vec<CalendarEvent>) =
            day_events.into_iter().partition(is_multi_day_event);
        let placed = position_timed_events(&timed_events, current_date);
        let show_all_day_section = !all_day_events.is_empty();
        let time_position = day_time_position_of(minute(), current_date);
        html::tag()
            .look(
                Look::new()
                    .hairline_t()
                    .border_color(theme().border)
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col(),
            )
            .data("slot=day-view", true)
            .child(
                TimeGridScroller::new()
                    .label(label)
                    .when(show_all_day_section, |parent| {
                        parent.child(all_day_band(
                            current_date,
                            all_day_events,
                            on_event_select.clone(),
                        ))
                    })
                    .child(
                        div()
                            .look(day_columns_look())
                            .child(
                                div()
                                    .look(Look::new().hairline_r().border_color(theme().border))
                                    .children(hour_labels(&hours)),
                            )
                            .child(
                                div()
                                    .look(Look::new().relative())
                                    .children(positioned_events(
                                        placed,
                                        CalendarView::Day,
                                        on_event_select,
                                    ))
                                    .when_some(time_position, |parent, position| {
                                        parent.child(current_time_line(position))
                                    })
                                    .children(quarter_slots(current_date, &hours, on_event_create)),
                            ),
                    ),
            )
    }
}
