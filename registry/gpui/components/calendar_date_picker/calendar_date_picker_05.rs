use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DateRange, DayPickerMode, DaySelection};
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

fn three_days_from(today: CalendarDate) -> DaySelection {
    let end = today.add_days(3);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

pub struct CalendarDatePicker05 {
    key: Key,
}

component!(CalendarDatePicker05);
ndekoui_gpui::default_new!(CalendarDatePicker05);

#[allow(dead_code)]
impl CalendarDatePicker05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let range = use_signal(window, cx, || three_days_from(today));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Range)
            .selected(range())
            .on_select(move |next| range.set(next))
    }
}
