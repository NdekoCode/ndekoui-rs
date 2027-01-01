use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection, WeekNumberContent};
use ndekoui_gpui::prelude::*;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn week_number_look() -> Look {
    Look::new()
        .flex()
        .size_9()
        .items_center()
        .justify_center()
        .tabular()
}

fn week_number_in_square(number: u32) -> AnyElement {
    div()
        .look(week_number_look())
        .child(number.to_string())
        .into_any_element()
}

pub struct CalendarDatePicker13 {
    key: Key,
}

component!(CalendarDatePicker13);
ndekoui_gpui::default_new!(CalendarDatePicker13);

#[allow(dead_code)]
impl CalendarDatePicker13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Single)
            .selected(date())
            .on_select(move |next| date.set(next))
            .fixed_weeks(true)
            .show_week_number(true)
            .week_number_content(WeekNumberContent(week_number_in_square))
    }
}
