use std::collections::HashMap;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::calendar_time::{
    Moment, add_days, add_months, day_number, day_of, is_same_day, is_today, month_name,
    month_year, narrow_weekday_name, start_of, weekday_month_day,
};
use super::constants::WEEK_STARTS_ON;
use super::navigation::day_key_of;
use super::types::CalendarEvent;
use super::use_roving_day::{RovingDay, use_roving_day};
use super::utils::{aria_current_date_of, event_count_label_of, event_day_counts_of, flag_of};

fn year_day_look() -> Look {
    Look::new()
        .mx_auto()
        .flex()
        .aspect_square()
        .w_full()
        .max_w_8()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(11.0))
        .tabular()
        .text_color(theme().foreground)
        .transition(
            Moves::COLORS | Moves::MOVE | Moves::SHADOW,
            150,
            Curve::OutStrong,
        )
        .unless_data("today", |look| {
            look.hover(|look| look.bg(theme().foreground.opacity(0.07)))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.9))
        .when_data("today", |look| {
            look.bg(theme().primary)
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme().primary_foreground)
        })
        .when_data("selected", |look| look.ring(px(1.5), theme().primary_ink))
        .at_container(px(896.0), |look| look.text_xs().line_height(rems(1.0)))
}

const DENSITY_LOOKS: [fn() -> Look; 4] = [
    || Look::new(),
    || Look::new().bg(theme().primary.opacity(0.09)),
    || Look::new().bg(theme().primary.opacity(0.18)),
    || Look::new().bg(theme().primary.opacity(0.3)),
];

const LEGEND: [(&str, fn() -> Look); 4] = [
    ("1 event", || Look::new().bg(theme().primary.opacity(0.09))),
    ("2 events", || Look::new().bg(theme().primary.opacity(0.18))),
    ("3 or more", || Look::new().bg(theme().primary.opacity(0.3))),
    ("Today", || Look::new().bg(theme().primary)),
];

const MONTHS_PER_YEAR: i32 = 12;

const REFERENCE_SUNDAY_DAYS: i64 = 3;

fn density_look_of(count: usize) -> Look {
    let level = count.min(DENSITY_LOOKS.len() - 1);
    (DENSITY_LOOKS[level])()
}

fn day_label_of(day: Moment, count: usize) -> String {
    let date = weekday_month_day(day);
    if count == 0 {
        return date;
    }
    let count_label = event_count_label_of(count);
    format!("{date}, {count_label}")
}

fn leading_blanks_of(month: Moment) -> u32 {
    let weekday = day_of(month).weekday();
    (weekday + 7 - WEEK_STARTS_ON) % 7
}

fn is_selected_day(day: Moment, selected_day: Option<Moment>) -> bool {
    let Some(selected_day) = selected_day else {
        return false;
    };
    is_same_day(day, selected_day)
}

fn weekday_initial_of(index: i64) -> &'static str {
    let reference_sunday = start_of(CalendarDate::from_days_since_epoch(REFERENCE_SUNDAY_DAYS));
    let weekday = add_days(reference_sunday, index + i64::from(WEEK_STARTS_ON));
    narrow_weekday_name(weekday)
}

#[derive(Clone)]
struct YearDayContext {
    roving: RovingDay,
    selected_day: Option<Moment>,
    on_day_select: EventHandler<Moment>,
}

fn year_day(day: Moment, count: usize, context: YearDayContext) -> AnyElement {
    let YearDayContext {
        roving,
        selected_day,
        on_day_select,
    } = context;
    let is_today_day = is_today(day);
    let is_selectable = selected_day.is_some();
    let is_selected = is_selected_day(day, selected_day);
    let looks = cn([year_day_look(), density_look_of(count)]);
    let select_day = {
        let day = day.clone();
        let roving = roving.clone();
        move |_: ClickEvent| {
            roving.remember_day(day);
            on_day_select.call(day);
        }
    };
    let key = day_key_of(day);
    let label = day_label_of(day, count);
    let number = day_number(day);
    html::button()
        .key(key.clone())
        .look(looks)
        .data("day", true)
        .data(format!("day={key}"), true)
        .data("today", flag_of(is_today_day).is_some())
        .data("selected", flag_of(is_selected).is_some())
        .data("selected=true", flag_of(is_selected).is_some())
        .tabindex(roving.tab_index_of(day))
        .aria_label(label)
        .when_some(aria_current_date_of(is_today_day), |parent, text| {
            parent.aria_current(text)
        })
        .aria_pressed(is_selectable && is_selected)
        .on_click(select_day)
        .on_focus({
            let roving = roving.clone();
            move |_| roving.remember_day(day)
        })
        .on_key_down(move |key_event| roving.handle_key_down(key_event))
        .child(number)
        .into_any_element()
}

fn month_heading(month: Moment, on_month_select: Option<EventHandler<Moment>>) -> AnyElement {
    let name = month_name(month);
    let Some(on_month_select) = on_month_select else {
        return div()
            .look(
                Look::new()
                    .px_1()
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(name)
            .into_any_element();
    };
    let label = format!("Open {}", month_year(month));
    div()
        .look(Look::new().flex())
        .child(
            html::button()
                .look(
                    Look::new()
                        .cursor_pointer()
                        .rounded(theme().radius_md)
                        .px_1()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .transition(Moves::COLORS, 150, Curve::Default)
                        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
                        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                )
                .aria_label(label)
                .on_click(move |_| on_month_select.call(month))
                .child(name),
        )
        .into_any_element()
}

fn year_month(
    month: Moment,
    counts: &HashMap<String, usize>,
    context: YearDayContext,
    on_month_select: Option<EventHandler<Moment>>,
) -> AnyElement {
    let month_day = day_of(month);
    let day_total = month_day.end_of_month().day();
    let blanks = leading_blanks_of(month);
    let label = month_year(month);
    let key = day_key_of(month);
    let days = (0..i64::from(day_total))
        .map(|index| {
            let day = add_days(month, index);
            let day_key = day_key_of(day);
            let count = counts.get(&day_key).copied().unwrap_or(0);
            (day, count)
        })
        .collect::<Vec<(Moment, usize)>>();
    div()
        .id(key)
        .look(Look::new().flex().min_w_0().flex_col().gap_1p5())
        .role(Role::Region)
        .aria_label(label)
        .child(month_heading(month, on_month_select))
        .child(
            div()
                .look(Look::new().grid().grid_cols(7))
                .data("aria-hidden", true)
                .children((0..7).map(|index| {
                    div()
                        .id(index as usize)
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_center()
                                .text_size(px(10.0))
                                .at_container(px(896.0), |look| look.text_size(px(11.0))),
                        )
                        .child(weekday_initial_of(index))
                })),
        )
        .child(
            div()
                .look(Look::new().grid().grid_cols(7).gap_y_0p5())
                .children((0..blanks).map(|blank| {
                    div()
                        .id(format!("blank-{blank}"))
                        .look(Look::new())
                        .data("aria-hidden", true)
                }))
                .children(
                    days.into_iter()
                        .map(|(day, count)| year_day(day, count, context.clone())),
                ),
        )
        .into_any_element()
}

fn year_legend() -> AnyElement {
    div()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap_x_4()
                .gap_y_1()
                .px_4()
                .pb_4()
                .text_xs()
                .line_height(rems(1.0))
                .at_container_named("year", px(576.0), |look| look.px_5()),
        )
        .data("aria-hidden", true)
        .children(LEGEND.into_iter().map(|(label, look)| {
            div()
                .id(label)
                .look(Look::new().flex().items_center().gap_1p5())
                .child(div().look(cn([Look::new().size_3().rounded_full(), look()])))
                .child(label)
        }))
        .into_any_element()
}

pub struct YearView {
    key: Key,
    current_date: Moment,
    events: Vec<CalendarEvent>,
    on_day_select: EventHandler<Moment>,
    on_month_select: Option<EventHandler<Moment>>,
    selected_day: Option<Moment>,
}

component!(YearView);

#[allow(dead_code)]
impl YearView {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self {
            key: Key::here(),
            current_date: 0,
            events,
            on_day_select: Callback::new(|_| {}),
            on_month_select: None,
            selected_day: None,
        }
    }

    pub fn current_date(mut self, current_date: Moment) -> Self {
        self.current_date = current_date;
        self
    }

    pub fn on_day_select(mut self, on_day_select: impl Fn(Moment) + 'static) -> Self {
        self.on_day_select = Callback::new(on_day_select);
        self
    }

    pub fn on_month_select(mut self, on_month_select: impl Fn(Moment) + 'static) -> Self {
        self.on_month_select = Some(Callback::new(on_month_select));
        self
    }

    pub fn selected_day(mut self, selected_day: Moment) -> Self {
        self.selected_day = Some(selected_day);
        self
    }
}

impl RenderOnce for YearView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            current_date,
            events,
            on_day_select,
            on_month_select,
            selected_day,
            ..
        } = self;

        let year_start = start_of(day_of(current_date).start_of_year());
        let next_year = add_months(year_start, MONTHS_PER_YEAR);
        let year_end = add_days(next_year, -1);
        let counts = event_day_counts_of(&events);
        let roving = use_roving_day(window, cx, current_date, year_start, year_end);
        let context = YearDayContext {
            roving,
            selected_day,
            on_day_select,
        };
        html::tag()
            .look(
                Look::new()
                    .container_named("year")
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll(),
            )
            .data("slot=year-view", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_x_5()
                            .gap_y_5()
                            .p_4()
                            .at_container_named("year", px(576.0), |look| {
                                look.grid_cols(3).gap_x_8().p_5()
                            })
                            .at_container_named("year", px(896.0), |look| look.grid_cols(4)),
                    )
                    .children((0..MONTHS_PER_YEAR).map(|index| {
                        year_month(
                            add_months(year_start, index),
                            &counts,
                            context.clone(),
                            on_month_select.clone(),
                        )
                    })),
            )
            .child(year_legend())
    }
}
