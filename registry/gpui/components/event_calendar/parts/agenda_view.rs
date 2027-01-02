use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use super::calendar_time::{
    Moment, add_days, day_number, day_of, is_today, short_month_name, short_weekday_name,
    weekday_month_day,
};
use super::constants::AGENDA_DAYS_TO_SHOW;
use super::event_list_row::EventListRow;
use super::navigation::day_key_of;
use super::types::CalendarEvent;
use super::utils::{agenda_events_for_day, flag_of};

#[derive(Clone, PartialEq)]
struct AgendaDay {
    day: Moment,
    events: Vec<CalendarEvent>,
}

fn agenda_days_of(current_date: Moment, events: &[CalendarEvent]) -> Vec<AgendaDay> {
    (0..AGENDA_DAYS_TO_SHOW)
        .map(|index| add_days(current_date, index))
        .map(|day| AgendaDay {
            day,
            events: agenda_events_for_day(events, day),
        })
        .filter(|agenda_day| !agenda_day.events.is_empty())
        .collect()
}

fn agenda_day_label_of(day: Moment) -> String {
    let date = weekday_month_day(day);
    if is_today(day) {
        return format!("Today, {date}");
    }
    date
}

fn shows_month_of(agenda_days: &[AgendaDay], index: usize) -> bool {
    if index == 0 {
        return true;
    }
    let previous_day = day_of(agenda_days[index - 1].day);
    let day = day_of(agenda_days[index].day);
    !previous_day.is_same_month(day)
}

fn agenda_empty_state() -> AnyElement {
    div()
        .look(
            Look::new()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_1()
                .px_4()
                .py_20()
                .text_center(),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .text_color(theme().muted_foreground)
                        .mb_2()
                        .flex()
                        .size_10()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .child(CalendarIcon::new().look(Look::new().size_5())),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(format!("No events in these {AGENDA_DAYS_TO_SHOW} days")),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_size(px(13.0)),
                )
                .child("Pick New event to plan one."),
        )
        .into_any_element()
}

fn agenda_date(day: Moment, shows_month: bool) -> AnyElement {
    let today = flag_of(is_today(day));
    let weekday = short_weekday_name(day);
    let number = day_number(day);
    let month = short_month_name(day);
    div()
        .look(
            Look::new()
                .group("date")
                .flex()
                .flex_col()
                .items_center()
                .pt_1p5()
                .line_height(relative(1.0)),
        )
        .data("aria-hidden", true)
        .data("today", today.is_some())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0))
                        .group_data("date", "today", |look| look.text_color(theme().primary_ink)),
                )
                .child(weekday),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .mt_1()
                        .text_lg()
                        .line_height(rems(1.75))
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular()
                        .group_data("date", "today", |look| look.text_color(theme().primary_ink)),
                )
                .child(number),
        )
        .when(shows_month, |parent| {
            parent.child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1()
                            .text_size(px(11.0)),
                    )
                    .child(month),
            )
        })
        .into_any_element()
}

fn agenda_row(
    event: CalendarEvent,
    day: Moment,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let picked = event.clone();
    let key = event.id.clone();
    div()
        .id(key)
        .child(
            EventListRow::new(event)
                .day(day)
                .on_click(move |_| on_event_select.call(picked.clone())),
        )
        .into_any_element()
}

fn agenda_group(
    agenda_days: &[AgendaDay],
    index: usize,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let agenda_day = agenda_days[index].clone();
    let day = agenda_day.day;
    let shows_month = shows_month_of(agenda_days, index);
    let label = agenda_day_label_of(day);
    let key = day_key_of(day);
    div()
        .id(key)
        .look(
            Look::new()
                .grid()
                .grid_columns(&[Track::Rem(3.0), Track::Fr(1.0)])
                .gap_1()
                .at_container(px(672.0), |look| {
                    look.grid_columns(&[Track::Rem(3.5), Track::Fr(1.0)])
                        .gap_2()
                }),
        )
        .child(agenda_date(day, shows_month))
        .child(
            div()
                .look(Look::new().flex().flex_col())
                .role(Role::List)
                .aria_label(label)
                .children(
                    agenda_day
                        .events
                        .into_iter()
                        .map(|event| agenda_row(event, day, on_event_select.clone())),
                ),
        )
        .into_any_element()
}

pub struct AgendaView {
    key: Key,
    current_date: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
}

component!(AgendaView);

#[allow(dead_code)]
impl AgendaView {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self {
            key: Key::here(),
            current_date: 0,
            events,
            on_event_select: Callback::new(|_| {}),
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
}

impl RenderOnce for AgendaView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            current_date,
            events,
            on_event_select,
            ..
        } = self;

        let agenda_days = agenda_days_of(current_date, &events);
        let has_events = !agenda_days.is_empty();
        html::tag()
            .look(
                Look::new()
                    .hairline_t()
                    .border_color(theme().border)
                    .using(|look, vars| look.max_h(vars.length("calendar-scroll-height")))
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll(),
            )
            .data("slot=agenda-view", true)
            .when(!has_events, |parent| parent.child(agenda_empty_state()))
            .when(has_events, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_4()
                                .p_2()
                                .at_container(px(672.0), |look| look.p_3()),
                        )
                        .role(Role::List)
                        .children((0..agenda_days.len()).map(|index| {
                            agenda_group(&agenda_days, index, on_event_select.clone())
                        })),
                )
            })
    }
}
