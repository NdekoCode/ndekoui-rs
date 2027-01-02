use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DateRange, DayPickerMode, DayPickerPart, DaySelection};
use ndekoui_gpui::prelude::*;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

const TO_RIGHT: f32 = 90.0;

const TO_LEFT: f32 = 270.0;

const HALF: f32 = 0.5;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

/// The half of the day that touches the rest of the range is tinted.
fn half_band(look: Look, degrees: f32) -> Look {
    let tint = theme().primary.opacity(0.08);
    let clear = tint.opacity(0.0);
    look.gradient(degrees, &[(clear, HALF), (tint, HALF)])
}

fn band_day_look() -> Look {
    Look::new()
        .relative()
        .before(|look| {
            look.absolute()
                .left_0()
                .right_0()
                .top(px(1.0))
                .bottom(px(1.0))
        })
        .when_data("range-start-only", |look| {
            look.before(|look| half_band(look, TO_RIGHT))
        })
        .when_data("range-end-only", |look| {
            look.before(|look| half_band(look, TO_LEFT))
        })
}

fn round_end_look() -> Look {
    Look::new()
        .rounded_full()
        .group_data("group", "range-start-only", |look| look.rounded_r_full())
        .group_data("group", "range-end-only", |look| look.rounded_l_full())
}

fn round_ends_with_band() -> Vec<(DayPickerPart, Look)> {
    vec![
        (DayPickerPart::Day, band_day_look()),
        (DayPickerPart::DayButton, round_end_look()),
    ]
}

fn three_days_from(today: CalendarDate) -> DaySelection {
    let end = today.add_days(3);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

pub struct CalendarDatePicker09 {
    key: Key,
}

component!(CalendarDatePicker09);
ndekoui_gpui::default_new!(CalendarDatePicker09);

#[allow(dead_code)]
impl CalendarDatePicker09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let range = use_signal(window, cx, || three_days_from(today));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Range)
            .selected(range())
            .on_select(move |next| range.set(next))
            .class_names(round_ends_with_band())
    }
}
