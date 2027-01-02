use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DateRange, DayPickerMode, Matcher};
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

fn closed_days(today: CalendarDate) -> Vec<Matcher> {
    let first_start = today.add_days(14);
    let first_end = today.add_days(16);
    let first_closure = DateRange::new(first_start, first_end);
    let second_start = today.add_days(23);
    let second_end = today.add_days(24);
    let second_closure = DateRange::new(second_start, second_end);
    vec![
        Matcher::Before(today),
        Matcher::Date(today),
        Matcher::DaysOfWeek(vec![0, 6]),
        Matcher::Range(first_closure),
        Matcher::Range(second_closure),
    ]
}

pub struct CalendarDatePicker06 {
    key: Key,
}

component!(CalendarDatePicker06);
ndekoui_gpui::default_new!(CalendarDatePicker06);

#[allow(dead_code)]
impl CalendarDatePicker06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Range)
            .disabled(closed_days(today))
            .exclude_disabled(true)
    }
}
