use ndekoui_gpui::aria_calendar::{CalendarDate, CalendarRange};
use ndekoui_gpui::aria_date_field::Label;
use ndekoui_gpui::aria_date_picker::{Button, DateRangePicker, Dialog, FieldError, Group, Popover};
use ndekoui_gpui::date::use_today;
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::calendar_rac::RangeCalendar;
use crate::components::ui::datefield_rac::{DATE_INPUT_STYLE, DateInput};
use crate::components::ui::label::label_recipe;

fn calendar_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .z(10)
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .when_data("hovered", |look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .when_data("focus-visible", |look| {
            look.ring(px(3.0), theme().ring.opacity(0.25))
        })
}

fn popover_look() -> Look {
    Look::new()
        .surface_raised()
        .z(50)
        .rounded(theme().radius_xl)
        .p_2()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .when_data("entering", |look| look.scale(0.95).opacity(0.0))
        .when_data("exiting", |look| {
            look.scale(0.95).opacity(0.0).transition_duration(100)
        })
}

fn range_error_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(rems(-0.125)).opacity(0.0))
}

const UNAVAILABLE_MESSAGE: &str = "This range includes booked days. Pick dates around them.";

fn booked_ranges_from(now: CalendarDate) -> [CalendarRange; 3] {
    [
        CalendarRange {
            start: now,
            end: now.add_days(5),
        },
        CalendarRange {
            start: now.add_days(14),
            end: now.add_days(16),
        },
        CalendarRange {
            start: now.add_days(23),
            end: now.add_days(24),
        },
    ]
}

fn ranges_overlap(first: CalendarRange, second: CalendarRange) -> bool {
    let ends_after_start = first.end >= second.start;
    let starts_before_end = first.start <= second.end;
    ends_after_start && starts_before_end
}

fn is_weekend(date: CalendarDate) -> bool {
    let weekday = date.weekday();
    let is_sunday = weekday == 0;
    let is_saturday = weekday == 6;
    is_sunday || is_saturday
}

fn is_date_unavailable(date: CalendarDate, now: Option<CalendarDate>) -> bool {
    let Some(now) = now else {
        return false;
    };
    let booked_ranges = booked_ranges_from(now);
    let is_booked = booked_ranges.iter().any(|range| range.contains(date));
    let is_on_weekend = is_weekend(date);
    is_booked || is_on_weekend
}

fn validate_range(range: CalendarRange, now: Option<CalendarDate>) -> Option<String> {
    let now = now?;
    let booked_ranges = booked_ranges_from(now);
    let overlaps_booking = booked_ranges
        .iter()
        .any(|booked| ranges_overlap(range, *booked));
    if overlaps_booking {
        return Some(UNAVAILABLE_MESSAGE.to_string());
    }
    None
}

pub struct Input43 {
    key: Key,
}

component!(Input43);
ndekoui_gpui::default_new!(Input43);

#[allow(dead_code)]
impl Input43 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input43 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_today(window, cx);
        let unavailable = use_callback(window, cx, {
            let today = today.clone();
            move |date: CalendarDate| {
                let now = *today.peek();
                is_date_unavailable(date, now)
            }
        });
        let validate = use_callback(window, cx, {
            let today = today.clone();
            move |range: CalendarRange| {
                let now = *today.peek();
                validate_range(range, now)
            }
        });
        let now = today();
        let group = cn([DATE_INPUT_STYLE(), Look::new().pr_8()]);
        DateRangePicker::new()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .is_date_unavailable({
                let unavailable = unavailable.clone();
                move |event| unavailable.call(event)
            })
            .validate(move |event| validate.call(event))
            .child(Label::new().look(label_recipe()).child("Stay dates"))
            .child(
                Group::new()
                    .look(group)
                    .child(DateInput::new().field_slot("start").unstyled(true))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground.opacity(0.75))
                                    .px_1p5(),
                            )
                            .data("aria-hidden", true)
                            .child("–"),
                    )
                    .child(DateInput::new().field_slot("end").unstyled(true))
                    .child(
                        Button::new()
                            .look(calendar_button_look())
                            .child(CalendarIcon::new().look(Look::new().size_4())),
                    ),
            )
            .child(FieldError::new().look(range_error_look()))
            .child(
                Popover::new().look(popover_look()).offset(6.0).child(
                    Dialog::new().look(Look::new().overflow_scroll()).child(
                        RangeCalendar::new()
                            .when_some(now, |parent, min_value| parent.min_value(min_value))
                            .is_date_unavailable(move |event| unavailable.call(event)),
                    ),
                ),
            )
    }
}
