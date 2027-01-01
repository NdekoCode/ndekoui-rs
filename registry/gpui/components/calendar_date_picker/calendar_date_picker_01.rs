use ndekoui_gpui::prelude::*;

use crate::components::ui::calendar_rac::Calendar;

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

pub struct CalendarDatePicker01 {
    key: Key,
}

component!(CalendarDatePicker01);
ndekoui_gpui::default_new!(CalendarDatePicker01);

#[allow(dead_code)]
impl CalendarDatePicker01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || Some(today));
        let look = cn([card_look(), settling_days_look()]);

        Calendar::new()
            .look(look)
            .value(date.into())
            .on_change(move |next| date.set(Some(next)))
            .today(today)
    }
}
