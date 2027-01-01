use ndekoui_gpui::day_picker::{DayPickerMode, DayPickerPart, DaySelection};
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

fn round_days() -> Vec<(DayPickerPart, Look)> {
    vec![(DayPickerPart::DayButton, Look::new().rounded_full())]
}

pub struct CalendarDatePicker08 {
    key: Key,
}

component!(CalendarDatePicker08);
ndekoui_gpui::default_new!(CalendarDatePicker08);

#[allow(dead_code)]
impl CalendarDatePicker08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Single)
            .selected(date())
            .on_select(move |next| date.set(next))
            .class_names(round_days())
    }
}
