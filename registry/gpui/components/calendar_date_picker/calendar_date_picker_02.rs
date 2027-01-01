use ndekoui_gpui::aria_calendar::{CalendarDate, CalendarRange};
use ndekoui_gpui::prelude::*;

use crate::components::ui::calendar_rac::RangeCalendar;

use super::parts::clock::clock_today;
use super::parts::settling_days::settling_days_look;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn three_days_from(today: CalendarDate) -> CalendarRange {
    let end = today.add_days(3);
    CalendarRange::between(today, end)
}

pub struct CalendarDatePicker02 {
    key: Key,
}

component!(CalendarDatePicker02);
ndekoui_gpui::default_new!(CalendarDatePicker02);

#[allow(dead_code)]
impl CalendarDatePicker02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let range = use_signal(window, cx, || Some(three_days_from(today)));
        let look = cn([card_look(), settling_days_look()]);

        RangeCalendar::new()
            .look(look)
            .value(range.into())
            .on_change(move |next| range.set(Some(next)))
            .today(today)
    }
}
