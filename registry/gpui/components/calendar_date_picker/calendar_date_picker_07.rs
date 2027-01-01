use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection};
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

fn planned_days(today: CalendarDate) -> DaySelection {
    let days = vec![
        today.add_days(-17),
        today.add_days(2),
        today.add_days(6),
        today.add_days(8),
    ];
    DaySelection::Multiple(days)
}

pub struct CalendarDatePicker07 {
    key: Key,
}

component!(CalendarDatePicker07);
ndekoui_gpui::default_new!(CalendarDatePicker07);

#[allow(dead_code)]
impl CalendarDatePicker07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let days = use_signal(window, cx, || planned_days(today));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Multiple)
            .selected(days())
            .on_select(move |next| days.set(next))
    }
}
